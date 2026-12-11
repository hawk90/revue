//! `StyleResolver` answers the same with its match cache as without
//!
//! The cache is keyed by node id. A cached answer that outlives a state
//! attribute change is a bug of its own (#1903), so here state changes are
//! followed by `clear_cache`.

use revue::dom::{DomId, DomNode, StyleResolver, WidgetMeta};
use revue::style::parse_css;

const CSS: &str = "
    Button { color: blue; }
    .primary { color: red; }
    #main { color: green; }
    [disabled] { color: gray; }
";

/// The selectors that match `node`, in the order they apply
fn matched(resolver: &mut StyleResolver<'_>, node: &DomNode) -> Vec<String> {
    resolver
        .match_node(node, |_| None)
        .iter()
        .map(|m| m.rule.selector.clone())
        .collect()
}

fn button(id: u64) -> DomNode {
    DomNode::new(
        DomId::new(id),
        WidgetMeta::new("Button").id("main").class("primary"),
    )
}

#[test]
fn a_second_match_of_the_same_node_gives_the_same_rules() {
    let sheet = parse_css(CSS).unwrap();
    let mut resolver = StyleResolver::new(&sheet);
    let node = button(1);
    let first = matched(&mut resolver, &node);
    assert_eq!(first, ["Button", ".primary", "#main"]);
    assert_eq!(matched(&mut resolver, &node), first);
    // Specificity comes back with the cached rules too
    let specs: Vec<_> = resolver
        .match_node(&node, |_| None)
        .iter()
        .map(|m| m.specificity)
        .collect();
    let mut sorted = specs.clone();
    sorted.sort();
    assert_eq!(specs, sorted);
}

#[test]
fn more_nodes_than_the_cache_holds_still_match_right() {
    let sheet = parse_css(CSS).unwrap();
    let mut resolver = StyleResolver::new(&sheet);
    // Past the cache size, so the first nodes are evicted and matched again
    let nodes: Vec<_> = (1..=600).map(button).collect();
    for _ in 0..2 {
        for node in &nodes {
            assert_eq!(
                matched(&mut resolver, node),
                ["Button", ".primary", "#main"]
            );
        }
    }
}

#[test]
fn a_node_that_matches_nothing_is_matched_again_each_time() {
    let sheet = parse_css(CSS).unwrap();
    let mut resolver = StyleResolver::new(&sheet);
    let mut node = DomNode::new(DomId::new(1), WidgetMeta::new("Text"));
    assert!(matched(&mut resolver, &node).is_empty());
    // Nothing was cached for it, so its new state is seen
    node.state.disabled = true;
    assert_eq!(matched(&mut resolver, &node), ["[disabled]"]);
}

#[test]
fn clear_cache_lets_a_changed_node_match_again() {
    let sheet = parse_css(CSS).unwrap();
    let mut resolver = StyleResolver::new(&sheet);
    let mut node = button(1);
    assert_eq!(
        matched(&mut resolver, &node),
        ["Button", ".primary", "#main"]
    );
    node.state.disabled = true;
    resolver.clear_cache();
    assert_eq!(
        matched(&mut resolver, &node),
        ["Button", ".primary", "[disabled]", "#main"]
    );
}

#[test]
fn a_resolver_from_cached_selectors_matches_like_a_new_one() {
    let sheet = parse_css(CSS).unwrap();
    let fresh = StyleResolver::new(&sheet);
    let mut cached = StyleResolver::with_cached_selectors(&sheet, &fresh.selectors);
    let mut fresh = StyleResolver::new(&sheet);
    for node in [
        button(1),
        DomNode::new(DomId::new(2), WidgetMeta::new("Text").class("primary")),
        DomNode::new(DomId::new(3), WidgetMeta::new("Text")),
    ] {
        assert_eq!(matched(&mut cached, &node), matched(&mut fresh, &node));
    }
}
