//! `DomTree` at its edges: nodes outside the root's tree, ids that name no
//! node, focus order, the lookups that miss, and repeated element ids

use revue::dom::{DomId, DomTree, NodeState, Query, WidgetMeta};

/// A parent id no node has
const MISSING: DomId = DomId(u64::MAX);

fn types(t: &DomTree, selector: &str) -> Vec<String> {
    t.query_all(selector)
        .iter()
        .map(|n| n.widget_type().to_string())
        .collect()
}

#[test]
fn a_child_of_a_missing_parent_is_kept_after_the_roots_tree() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    let orphan = t.add_child(MISSING, WidgetMeta::new("Orphan"));
    t.add_child(orphan, WidgetMeta::new("Leaf"));
    t.add_child(root, WidgetMeta::new("Child"));

    assert_eq!(t.len(), 4);
    assert_eq!(t.get(orphan).unwrap().parent, Some(MISSING));
    // Document order: the root's tree, then the rest from its top node
    assert_eq!(types(&t, "*"), ["Root", "Child", "Orphan", "Leaf"]);
    assert_eq!(
        t.query_one("Orphan, Leaf").map(|n| n.widget_type()),
        Some("Orphan")
    );
    assert_eq!(types(&t, "Orphan > Leaf"), ["Leaf"]);
    assert_eq!(t.ancestors_of(orphan), [orphan]);
    assert!(t.following_siblings_of(orphan).is_empty());

    // Removing it takes its subtree and leaves the root's tree
    t.remove(orphan);
    assert_eq!(types(&t, "*"), ["Root", "Child"]);
    assert!(t.get_by_type("Leaf").is_empty());
}

#[test]
fn an_earlier_root_comes_after_the_current_one() {
    let mut t = DomTree::new();
    let first = t.create_root(WidgetMeta::new("First"));
    t.add_child(first, WidgetMeta::new("A"));
    let second = t.create_root(WidgetMeta::new("Second"));
    t.add_child(second, WidgetMeta::new("B"));

    assert_eq!(t.root_id(), Some(second));
    assert_eq!(types(&t, "*"), ["Second", "B", "First", "A"]);

    // Without a root, every node is still found, in creation order
    t.remove(second);
    assert_eq!(t.root_id(), None);
    assert!(t.root().is_none());
    assert_eq!(types(&t, "*"), ["First", "A"]);
}

#[test]
fn focusable_in_order_walks_the_tree_and_skips_disabled() {
    let mut t = DomTree::new();
    assert!(t.focusable_in_order().is_empty());

    let root = t.create_root(WidgetMeta::new("Root"));
    let group = t.add_child(root, WidgetMeta::new("Group"));
    let b = t.add_child(group, WidgetMeta::new("Button").focusable());
    t.add_child(group, WidgetMeta::new("Button").focusable().disabled(true));
    let a = t.add_child(root, WidgetMeta::new("Input").focusable());
    t.add_child(root, WidgetMeta::new("Text"));

    // Document order, not the order they were made in
    assert_eq!(t.focusable_in_order(), [b, a]);
}

#[test]
fn ids_that_name_no_node_change_nothing() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    let child = t.add_child(root, WidgetMeta::new("Child"));
    t.set_focused(Some(child));
    t.set_hovered(Some(child));

    // Focusing a missing node clears focus and focuses nothing
    t.set_focused(Some(MISSING));
    assert!(t.nodes().all(|n| !n.state.focused));
    // Hovering one clears hover
    t.set_hovered(Some(MISSING));
    assert!(t.nodes().all(|n| !n.state.hovered));

    t.set_state(
        MISSING,
        NodeState {
            disabled: true,
            ..NodeState::default()
        },
    );
    assert!(t.nodes().all(|n| !n.state.disabled));

    t.remove(MISSING);
    assert_eq!(t.len(), 2);
    assert_eq!(t.focus_target(MISSING), None);
    assert!(t.ancestors_of(MISSING).is_empty());
    assert!(t.following_siblings_of(MISSING).is_empty());
    assert!(t.get(MISSING).is_none());
}

#[test]
fn lookups_that_miss_are_empty() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root").class("a"));
    t.add_child(root, WidgetMeta::new("Child").class("a"));

    assert_eq!(t.get_by_class("a").len(), 2);
    assert!(t.get_by_class("b").is_empty());
    assert_eq!(t.get_by_type("Child").len(), 1);
    assert!(t.get_by_type("Other").is_empty());
    assert!(t.get_by_id("none").is_none());
    assert!(t.query_one("Other").is_none());
}

#[test]
fn an_invalid_selector_finds_nothing() {
    let mut t = DomTree::new();
    t.create_root(WidgetMeta::new("Root"));
    for bad in ["Root!", ":unknown", "[a%=b]"] {
        assert!(t.query_all(bad).is_empty(), "{bad}");
        assert!(t.query_one(bad).is_none(), "{bad}");
    }
    // An empty list is valid and finds nothing either
    assert!(t.query_all("").is_empty());
}

#[test]
fn clearing_the_selector_cache_keeps_the_answers() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    t.add_child(root, WidgetMeta::new("Child").class("a"));

    assert_eq!(types(&t, ".a"), ["Child"]);
    t.clear_selector_cache();
    assert_eq!(types(&t, ".a"), ["Child"]);
    // A selector first parsed after the clear
    assert_eq!(types(&t, "Root > .a"), ["Child"]);
}

/// The widget type `get_by_id` finds
fn by_id(t: &DomTree, id: &str) -> Option<String> {
    t.get_by_id(id).map(|n| n.widget_type().to_string())
}

#[test]
fn a_repeated_id_finds_the_first_in_document_order_like_the_selector() {
    let mut t = DomTree::new();
    let r = t.create_root(WidgetMeta::new("Root"));
    let a = t.add_child(r, WidgetMeta::new("A").id("x"));
    let b = t.add_child(r, WidgetMeta::new("B").id("x"));
    assert_eq!(by_id(&t, "x").as_deref(), Some("A"));
    assert_eq!(t.query_one("#x").map(|n| n.id), Some(a));

    // Removing one leaves the other findable (#1902)
    t.remove(a);
    assert_eq!(by_id(&t, "x").as_deref(), Some("B"));
    assert_eq!(t.query_one("#x").map(|n| n.id), Some(b));
    t.remove(b);
    assert_eq!(by_id(&t, "x"), None);
}

#[test]
fn a_repeated_id_follows_document_order_not_the_order_nodes_were_added() {
    let mut t = DomTree::new();
    let r = t.create_root(WidgetMeta::new("Root"));
    let first = t.add_child(r, WidgetMeta::new("First"));
    let second = t.add_child(r, WidgetMeta::new("Second"));
    t.add_child(second, WidgetMeta::new("Late").id("x"));
    // Added later, but it comes first in the document
    t.add_child(first, WidgetMeta::new("Early").id("x"));
    assert_eq!(by_id(&t, "x").as_deref(), Some("Early"));
    assert_eq!(types(&t, "#x"), ["Early", "Late"]);
}

#[test]
fn a_repeated_id_outside_the_roots_tree_is_still_found() {
    let mut t = DomTree::new();
    t.create_root(WidgetMeta::new("Root"));
    let a = t.add_child(MISSING, WidgetMeta::new("A").id("x"));
    let b = t.add_child(MISSING, WidgetMeta::new("B").id("x"));
    // Nodes outside it come in the order they were made, as `#x` finds them
    assert_eq!(t.get_by_id("x").map(|n| n.id), Some(a));
    assert_eq!(t.query_one("#x").map(|n| n.id), Some(a));
    t.remove(a);
    assert_eq!(t.get_by_id("x").map(|n| n.id), Some(b));
}

#[test]
fn class_and_type_lookups_follow_document_order_like_the_selectors() {
    let mut t = DomTree::new();
    let r = t.create_root(WidgetMeta::new("Root"));
    let first = t.add_child(r, WidgetMeta::new("First"));
    let second = t.add_child(r, WidgetMeta::new("Second"));
    // Added first, but under the later parent
    t.add_child(second, WidgetMeta::new("Item").class("c").id("late"));
    t.add_child(first, WidgetMeta::new("Item").class("c").id("early"));

    let ids = |nodes: Vec<&revue::dom::DomNode>| -> Vec<String> {
        nodes
            .iter()
            .map(|n| n.element_id().unwrap_or("").to_string())
            .collect()
    };
    // #1915: these returned the order the nodes were added in
    assert_eq!(ids(t.get_by_class("c").iter().collect()), ["early", "late"]);
    assert_eq!(
        ids(t.get_by_type("Item").iter().collect()),
        ["early", "late"]
    );
    assert_eq!(ids(t.query_all(".c").iter().collect()), ["early", "late"]);
    assert_eq!(ids(t.query_all("Item").iter().collect()), ["early", "late"]);
    // One node needs no ordering
    assert_eq!(t.get_by_type("Root").len(), 1);
    assert!(t.get_by_class("none").is_empty());
}

#[test]
fn removing_a_node_keeps_the_others_in_the_class_and_type_lookups() {
    let mut t = DomTree::new();
    let r = t.create_root(WidgetMeta::new("Root"));
    let gone = t.add_child(r, WidgetMeta::new("Item").class("c").id("gone"));
    t.add_child(r, WidgetMeta::new("Item").class("c").id("kept"));

    t.remove(gone);
    let ids = |nodes: revue::dom::QueryResult<'_>| -> Vec<String> {
        nodes
            .into_iter()
            .map(|n| n.element_id().unwrap_or("").to_string())
            .collect()
    };
    assert_eq!(ids(t.get_by_class("c")), ["kept"]);
    assert_eq!(ids(t.get_by_type("Item")), ["kept"]);
}

#[test]
fn following_siblings_are_only_the_ones_after_the_node() {
    let mut t = DomTree::new();
    let r = t.create_root(WidgetMeta::new("Root"));
    let first = t.add_child(r, WidgetMeta::new("A"));
    let middle = t.add_child(r, WidgetMeta::new("B"));
    let last = t.add_child(r, WidgetMeta::new("C"));

    assert_eq!(t.following_siblings_of(first), [middle, last]);
    assert_eq!(t.following_siblings_of(middle), [last]);
    assert!(t.following_siblings_of(last).is_empty());
}

#[test]
fn focus_goes_to_the_nearest_enabled_focusable_ancestor_or_nowhere() {
    let mut t = DomTree::new();
    let root = t.create_root(WidgetMeta::new("Root"));
    let panel = t.add_child(root, WidgetMeta::new("Panel").focusable());
    let off = t.add_child(panel, WidgetMeta::new("Button").focusable().disabled(true));
    let label = t.add_child(off, WidgetMeta::new("Text"));
    let loose = t.add_child(root, WidgetMeta::new("Text"));

    assert_eq!(t.focus_target(panel), Some(panel));
    // The disabled button is passed over, not a dead end
    assert_eq!(t.focus_target(label), Some(panel));
    // Up to the root and past it with nothing focusable
    assert_eq!(t.focus_target(loose), None);
}
