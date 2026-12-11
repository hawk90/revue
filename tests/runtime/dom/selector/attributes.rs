//! What each attribute selector finds in a tree
//!
//! The DOM has no attribute bag: `class`, `id`, `type` and the boolean states
//! stand in for attributes. Cases the matcher gets wrong today are left out
//! and tracked: class order (#1898), empty values (#1899), operators an
//! attribute ignores (#1900).

use revue::dom::{DomId, DomTree, Query, WidgetMeta};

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
