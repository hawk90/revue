//! What each attribute selector finds in a tree
//!
//! The DOM has no attribute bag: `class`, `id`, `type` and the boolean states
//! stand in for attributes. `class` is a set: `=` compares sets and the other
//! operators test each class.

use revue::dom::{
    parse_selector, AttributeOp, AttributeSelector, DomId, DomTree, Query, Selector, SelectorPart,
    WidgetMeta,
};

/// `Root > [Button#main.primary.btn-large (disabled, checked), Text#title.note
/// (selected), Box]`
fn tree() -> (DomTree, DomId) {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    t.add_child(
        root,
        WidgetMeta::new("Button")
            .id("main")
            .class("primary")
            .class("btn-large")
            .disabled(true)
            .checked(true),
    );
    t.add_child(
        root,
        WidgetMeta::new("Text")
            .id("title")
            .class("note")
            .selected(true),
    );
    t.add_child(root, WidgetMeta::new("Box"));
    (t, root)
}

/// The widget types `selector` finds, in document order
fn found(t: &DomTree, selector: &str) -> Vec<String> {
    t.query_all(selector)
        .iter()
        .map(|n| n.widget_type().to_string())
        .collect()
}

#[test]
fn class_attribute() {
    let (t, _) = tree();
    // Present when the node has any class
    assert_eq!(found(&t, "[class]"), ["Button", "Text"]);
    // One of the classes, as a whole word
    assert_eq!(found(&t, "[class~=primary]"), ["Button"]);
    assert_eq!(found(&t, "[class~=prim]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[class~=PRIMARY]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[class~=PRIMARY i]"), ["Button"]);
    // The whole class list, on a node with one class
    assert_eq!(found(&t, "[class=note]"), ["Text"]);
    assert_eq!(found(&t, "[class=NOTE]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[class=NOTE i]"), ["Text"]);
    assert_eq!(found(&t, "[class=not]"), [] as [&str; 0]);
}

#[test]
fn class_substring_operators_test_each_class() {
    let (t, _) = tree();
    for (selector, expected) in [
        ("[class*=rim]", vec!["Button"]),
        ("[class*=RIM]", vec![]),
        ("[class*=RIM i]", vec!["Button"]),
        ("[class^=btn]", vec!["Button"]),
        ("[class^=BTN]", vec![]),
        ("[class^=BTN i]", vec!["Button"]),
        ("[class^=large]", vec![]),
        ("[class$=large]", vec!["Button"]),
        ("[class$=LARGE]", vec![]),
        ("[class$=LARGE i]", vec!["Button"]),
        ("[class$=btn]", vec![]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn class_dash_match_is_the_word_or_its_dash_prefix() {
    let (t, _) = tree();
    // `btn` is a prefix of `btn-large` followed by a dash
    assert_eq!(found(&t, "[class|=btn]"), ["Button"]);
    // The whole word matches as well
    assert_eq!(found(&t, "[class|=note]"), ["Text"]);
    assert_eq!(found(&t, "[class|=NOTE i]"), ["Text"]);
    assert_eq!(found(&t, "[class|=BTN i]"), ["Button"]);
    // A prefix without the dash does not
    assert_eq!(found(&t, "[class|=bt]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[class|=BTN]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[class|=primary-x]"), [] as [&str; 0]);
}

#[test]
fn id_attribute() {
    let (t, _) = tree();
    for (selector, expected) in [
        ("[id]", vec!["Button", "Text"]),
        ("[id=main]", vec!["Button"]),
        ("[id=MAIN]", vec![]),
        ("[id=MAIN i]", vec!["Button"]),
        ("[id=mai]", vec![]),
        ("[id^=ma]", vec!["Button"]),
        ("[id^=MA]", vec![]),
        ("[id^=MA i]", vec!["Button"]),
        ("[id^=ain]", vec![]),
        ("[id$=tle]", vec!["Text"]),
        ("[id$=TLE]", vec![]),
        ("[id$=TLE i]", vec!["Text"]),
        ("[id$=tit]", vec![]),
        ("[id*=it]", vec!["Text"]),
        ("[id*=IT]", vec![]),
        ("[id*=IT i]", vec!["Text"]),
        ("[id*=xyz]", vec![]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn type_attribute_is_the_widget_type() {
    let (t, _) = tree();
    for (selector, expected) in [
        ("[type]", vec!["Root", "Button", "Text", "Box"]),
        ("[type=Button]", vec!["Button"]),
        ("[type=button]", vec![]),
        ("[type=button i]", vec!["Button"]),
        ("[type*=ex]", vec!["Text"]),
        ("[type*=EX]", vec![]),
        ("[type*=EX i]", vec!["Text"]),
        ("[type*=zz]", vec![]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn boolean_state_attributes() {
    let (t, _) = tree();
    for (selector, expected) in [
        ("[disabled]", vec!["Button"]),
        ("[disabled=true]", vec!["Button"]),
        ("[disabled=1]", vec!["Button"]),
        ("[disabled=\"\"]", vec!["Button"]),
        // Any other value asks for the state to be off
        ("[disabled=false]", vec!["Root", "Text", "Box"]),
        ("[checked]", vec!["Button"]),
        ("[checked=true]", vec!["Button"]),
        ("[checked=1]", vec!["Button"]),
        ("[checked=\"\"]", vec!["Button"]),
        ("[checked=no]", vec!["Root", "Text", "Box"]),
        ("[selected]", vec!["Text"]),
        ("[selected=true]", vec!["Text"]),
        ("[selected=1]", vec!["Text"]),
        ("[selected=\"\"]", vec!["Text"]),
        ("[selected=0]", vec!["Root", "Button", "Box"]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn class_equals_compares_the_class_set_in_any_order() {
    // The classes are a hash set, so a joined string would change order from
    // one tree to the next (#1898); build many to cover several orders
    for _ in 0..50 {
        let mut t = DomTree::new();
        let root = t.create_root(WidgetMeta::new("Root"));
        t.add_child(root, WidgetMeta::new("Button").class("a").class("b"));
        for (selector, expected) in [
            ("[class=\"a b\"]", vec!["Button"]),
            ("[class=\"b a\"]", vec!["Button"]),
            ("[class=\" b   a \"]", vec!["Button"]),
            ("[class=\"a b a\"]", vec!["Button"]),
            ("[class=\"A B\" i]", vec!["Button"]),
            ("[class=\"A B\"]", vec![]),
            // A subset or a superset is not the same set
            ("[class=a]", vec![]),
            ("[class=\"a a\"]", vec![]),
            ("[class=\"a b c\"]", vec![]),
        ] {
            assert_eq!(found(&t, selector), expected, "{selector}");
        }
    }
}

#[test]
fn an_empty_value_matches_what_css_matches() {
    let (t, _) = tree();
    for selector in [
        // A node without an id has no id attribute to compare (#1899)
        "[id=\"\"]",
        // ^= $= *= with an empty value represent nothing
        "[id^=\"\"]",
        "[id$=\"\"]",
        "[id*=\"\"]",
        "[class^=\"\"]",
        "[class$=\"\"]",
        "[class*=\"\"]",
        "[type^=\"\"]",
        "[type$=\"\"]",
        "[type*=\"\"]",
        // ~= needs one non-empty word
        "[class~=\"\"]",
        "[class~=\"primary note\"]",
        "[type~=\"\"]",
        // A node without classes has no class attribute
        "[class=\"\"]",
    ] {
        assert_eq!(found(&t, selector), [] as [&str; 0], "{selector}");
    }
}

#[test]
fn id_and_type_take_every_operator() {
    let (t, _) = tree();
    for (selector, expected) in [
        // The whole id is one word (#1900)
        ("[id~=main]", vec!["Button"]),
        ("[id~=mai]", vec![]),
        ("[id|=main]", vec!["Button"]),
        ("[id|=MAIN i]", vec!["Button"]),
        ("[id|=ma]", vec![]),
        ("[type~=Text]", vec!["Text"]),
        ("[type~=Tex]", vec![]),
        ("[type|=Box]", vec!["Box"]),
        ("[type|=Bo]", vec![]),
        ("[type^=But]", vec!["Button"]),
        ("[type^=BUT i]", vec!["Button"]),
        ("[type^=ton]", vec![]),
        ("[type$=ox]", vec!["Box"]),
        ("[type$=OX i]", vec!["Box"]),
        ("[type$=Bo]", vec![]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn a_dash_prefixed_id_matches_dash_match() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    t.add_child(root, WidgetMeta::new("Button").id("nav-left"));
    assert_eq!(found(&t, "[id|=nav]"), ["Button"]);
    assert_eq!(found(&t, "[id|=na]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[id|=nav-left]"), ["Button"]);
}

#[test]
fn state_attributes_take_presence_and_equals_only() {
    let (t, _) = tree();
    for selector in [
        "[disabled^=t]",
        "[disabled*=\"\"]",
        "[checked~=true]",
        "[selected|=true]",
        "[selected$=e]",
    ] {
        assert_eq!(found(&t, selector), [] as [&str; 0], "{selector}");
    }
    assert_eq!(found(&t, "[disabled=TRUE i]"), ["Button"]);
    assert_eq!(found(&t, "[disabled=TRUE]"), ["Root", "Text", "Box"]);
}

#[test]
fn focus_and_hover_attributes_follow_the_node_state() {
    let (mut t, _) = tree();
    for selector in ["[focused]", "[focus]", "[hovered]", "[hover]"] {
        assert_eq!(found(&t, selector), [] as [&str; 0], "{selector}");
    }

    let text = t.get_by_id("title").unwrap().id;
    t.set_focused(Some(text));
    t.set_hovered(Some(text));
    assert_eq!(found(&t, "[focused]"), ["Text"]);
    assert_eq!(found(&t, "[focus]"), ["Text"]);
    // Hover reaches the ancestors too
    assert_eq!(found(&t, "[hovered]"), ["Root", "Text"]);
    assert_eq!(found(&t, "[hover]"), ["Root", "Text"]);
    // = works as on the other states (#1900)
    for name in ["focused", "focus"] {
        assert_eq!(found(&t, &format!("[{name}=true]")), ["Text"]);
        assert_eq!(
            found(&t, &format!("[{name}=false]")),
            ["Root", "Button", "Box"]
        );
    }
    for name in ["hovered", "hover"] {
        assert_eq!(found(&t, &format!("[{name}=true]")), ["Root", "Text"]);
        assert_eq!(found(&t, &format!("[{name}=false]")), ["Button", "Box"]);
    }
}

#[test]
fn an_unknown_attribute_matches_nothing() {
    let (t, _) = tree();
    assert_eq!(found(&t, "[href]"), [] as [&str; 0]);
    assert_eq!(found(&t, "[href=main]"), [] as [&str; 0]);
}

#[test]
fn universal_with_something_else_still_checks_it() {
    let (mut t, _) = tree();
    let text = t.get_by_id("title").unwrap().id;
    t.set_focused(Some(text));
    for (selector, expected) in [
        ("*", vec!["Root", "Button", "Text", "Box"]),
        ("*#main", vec!["Button"]),
        ("*.note", vec!["Text"]),
        ("*:focus", vec!["Text"]),
        ("*[disabled]", vec!["Button"]),
    ] {
        assert_eq!(found(&t, selector), expected, "{selector}");
    }
}

#[test]
fn a_node_whose_parent_is_missing_has_no_ancestors_to_match() {
    let (mut t, _) = tree();
    // A parent id no node has
    let orphan = t.add_child(DomId::new(u64::MAX), WidgetMeta::new("Orphan"));
    assert_eq!(found(&t, "Orphan"), ["Orphan"]);
    assert_eq!(found(&t, "* Orphan"), [] as [&str; 0]);
    assert_eq!(found(&t, "* > Orphan"), [] as [&str; 0]);
    assert_eq!(found(&t, "* + Orphan"), [] as [&str; 0]);
    assert_eq!(found(&t, "* ~ Orphan"), [] as [&str; 0]);
    assert!(t.get(orphan).is_some());
}

#[test]
fn attribute_selectors_can_be_read_and_built_outside_the_crate() {
    // The types of `SelectorPart::attributes` are named from `revue::dom` (#1905)
    let parsed = parse_selector("Button[id^=ma i]").unwrap();
    let attr: &AttributeSelector = &parsed.target().unwrap().attributes[0];
    assert_eq!(attr.name, "id");
    assert_eq!(attr.op, AttributeOp::StartsWith);
    assert_eq!(attr.value.as_deref(), Some("ma"));
    assert!(attr.case_insensitive);

    // Built by hand, it prints and parses back the same
    let mut part = SelectorPart::element("Button");
    part.attributes.push(AttributeSelector {
        name: "id".to_string(),
        op: AttributeOp::StartsWith,
        value: Some("ma".to_string()),
        case_insensitive: true,
    });
    let built = Selector::new(part);
    // `Selector` has no `PartialEq`; the printed forms stand in for it
    assert_eq!(built.to_string(), parsed.to_string());
    assert_eq!(
        parse_selector(&built.to_string()).unwrap().to_string(),
        built.to_string()
    );
}

#[test]
fn a_node_without_a_widget_type_has_no_type_attribute() {
    let (mut t, root) = tree();
    t.add_child(root, WidgetMeta::new("").id("untyped"));
    assert_eq!(t.query_all("[type]").len(), 4, "the four typed nodes only");
    assert!(t.query_one("#untyped[type]").is_none());
    assert!(t.query_one("#untyped[type=\"\"]").is_none());
    assert!(t.query_one("#untyped").is_some());
}
