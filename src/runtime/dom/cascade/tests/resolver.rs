//! StyleResolver tests

use crate::dom::cascade::resolver::StyleResolver;
use crate::dom::node::{DomNode, WidgetMeta};
use crate::dom::DomId;
use crate::style::{Declaration, Rule, StyleSheet};

fn create_test_stylesheet() -> StyleSheet {
    StyleSheet {
        rules: vec![
            Rule {
                selector: "Button".to_string(),
                declarations: vec![Declaration {
                    property: "padding".to_string(),
                    value: "1".to_string(),
                }],
            },
            Rule {
                selector: ".primary".to_string(),
                declarations: vec![Declaration {
                    property: "background".to_string(),
                    value: "blue".to_string(),
                }],
            },
            Rule {
                selector: "#submit".to_string(),
                declarations: vec![Declaration {
                    property: "width".to_string(),
                    value: "100".to_string(),
                }],
            },
        ],
        variables: std::collections::HashMap::new(),
        keyframes: std::collections::HashMap::new(),
    }
}

fn create_button_node(id: u64) -> DomNode {
    let dom_id = DomId::new(id);
    DomNode::new(dom_id, WidgetMeta::new("Button"))
}

fn create_node_with_class(id: u64, widget_type: &str, class: &str) -> DomNode {
    let dom_id = DomId::new(id);
    DomNode::new(dom_id, WidgetMeta::new(widget_type).class(class))
}

fn create_node_with_id(id: u64, widget_type: &str, element_id: &str) -> DomNode {
    let dom_id = DomId::new(id);
    DomNode::new(dom_id, WidgetMeta::new(widget_type).id(element_id))
}

#[test]
fn test_resolver_new() {
    let stylesheet = create_test_stylesheet();
    let resolver = StyleResolver::new(&stylesheet);

    // Should have parsed 3 selectors
    assert_eq!(resolver.selectors.len(), 3);
}

#[test]
fn test_resolver_match_by_type() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    let node = create_button_node(1);
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].rule.selector, "Button");
}

#[test]
fn test_resolver_match_by_class() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    let node = create_node_with_class(1, "Text", "primary");
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].rule.selector, ".primary");
}

#[test]
fn test_resolver_match_by_id() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    let node = create_node_with_id(1, "Button", "submit");
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    let selectors: Vec<&str> = matches.iter().map(|m| m.rule.selector.as_str()).collect();
    // The type rule and the id rule, the id one last (it wins)
    assert_eq!(selectors, ["Button", "#submit"]);
}

#[test]
fn test_resolver_match_multiple() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    // Node that matches type, class, and id
    let dom_id = DomId::new(1);
    let node = DomNode::new(
        dom_id,
        WidgetMeta::new("Button").class("primary").id("submit"),
    );
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    // Should match all 3 rules
    assert_eq!(matches.len(), 3);

    // Should be sorted by specificity (type < class < id)
    assert_eq!(matches[0].rule.selector, "Button");
    assert_eq!(matches[1].rule.selector, ".primary");
    assert_eq!(matches[2].rule.selector, "#submit");
}

#[test]
fn test_resolver_no_match() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    let dom_id = DomId::new(1);
    let node = DomNode::new(dom_id, WidgetMeta::new("Text")); // No matching rules
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    assert_eq!(matches.len(), 0);
}

#[test]
fn compute_style_applies_only_the_matching_rules() {
    let stylesheet = create_test_stylesheet();
    let mut resolver = StyleResolver::new(&stylesheet);

    let node = create_button_node(1);
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let style = resolver.compute_style(&node, get_node);
    // `Button { padding: 1 }` applies
    assert_eq!(style.spacing.padding, crate::style::Spacing::all(1));
    // `.primary` and `#submit` do not match a plain Button
    let default = crate::style::Style::default();
    assert_eq!(style.visual.background, default.visual.background);
    assert_eq!(style.sizing.width, default.sizing.width);
}

#[test]
fn with_cached_selectors_matches_with_the_given_selectors_not_a_reparse() {
    let stylesheet = create_test_stylesheet();
    let node = DomNode::new(
        DomId::new(1),
        WidgetMeta::new("Button").class("primary").id("submit"),
    );
    fn matched(resolver: &mut StyleResolver<'_>, node: &DomNode) -> Vec<String> {
        resolver
            .match_node(node, |_| None)
            .iter()
            .map(|m| m.rule.selector.clone())
            .collect()
    }

    // All the parsed selectors: the same answer as a fresh resolver
    let cached = StyleResolver::new(&stylesheet).selectors;
    let mut all = StyleResolver::with_cached_selectors(&stylesheet, &cached);
    assert_eq!(matched(&mut all, &node), ["Button", ".primary", "#submit"]);

    // Only the `#submit` selector: only its rule matches, though the
    // stylesheet has all three
    let only_id: Vec<_> = cached
        .iter()
        .filter(|(_, rule)| *rule == 2)
        .cloned()
        .collect();
    let mut one = StyleResolver::with_cached_selectors(&stylesheet, &only_id);
    assert_eq!(matched(&mut one, &node), ["#submit"]);
}

#[test]
fn test_resolver_invalid_selector() {
    let stylesheet = StyleSheet {
        rules: vec![Rule {
            selector: "[invalid".to_string(), // Invalid selector syntax
            declarations: vec![],
        }],
        variables: std::collections::HashMap::new(),
        keyframes: std::collections::HashMap::new(),
    };
    let resolver = StyleResolver::new(&stylesheet);

    // Invalid selectors should be skipped
    assert_eq!(resolver.selectors.len(), 0);
}

#[test]
fn test_universal_selector() {
    let stylesheet = StyleSheet {
        rules: vec![Rule {
            selector: "*".to_string(),
            declarations: vec![Declaration {
                property: "color".to_string(),
                value: "white".to_string(),
            }],
        }],
        variables: std::collections::HashMap::new(),
        keyframes: std::collections::HashMap::new(),
    };
    let mut resolver = StyleResolver::new(&stylesheet);

    let node = create_button_node(1);
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let matches = resolver.match_node(&node, get_node);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].rule.selector, "*");
}

#[test]
fn test_compute_style_with_inline() {
    let stylesheet = StyleSheet {
        rules: vec![Rule {
            selector: "Button".to_string(),
            declarations: vec![Declaration {
                property: "opacity".to_string(),
                value: "0.5".to_string(),
            }],
        }],
        variables: std::collections::HashMap::new(),
        keyframes: std::collections::HashMap::new(),
    };
    let mut resolver = StyleResolver::new(&stylesheet);

    let dom_id = DomId::new(1);
    let mut node = DomNode::new(dom_id, WidgetMeta::new("Button"));
    // Set inline style
    let mut inline = crate::style::Style::default();
    inline.visual.opacity = 0.8;
    node.inline_style = Some(inline);

    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let style = resolver.compute_style(&node, get_node);
    // Inline style should override rule
    assert!((style.visual.opacity - 0.8).abs() < 0.001);
}

/// Inline fields beyond the first few used to be dropped by the merge, so the
/// stylesheet's value showed instead.
#[test]
fn inline_position_z_index_and_text_align_beat_a_rule() {
    use crate::style::{Position, TextAlign};

    let stylesheet =
        crate::style::parse_css("Button { position: relative; z-index: 1; text-align: center; }")
            .unwrap();
    let mut resolver = StyleResolver::new(&stylesheet);

    let mut node = DomNode::new(DomId::new(1), WidgetMeta::new("Button"));
    let mut inline = crate::style::Style::default();
    inline.layout.position = Position::Absolute;
    inline.visual.z_index = 5;
    inline.visual.text_align = TextAlign::Right;
    node.inline_style = Some(inline);

    let style = resolver.compute_style(&node, |_| None);
    assert_eq!(style.layout.position, Position::Absolute);
    assert_eq!(style.visual.z_index, 5);
    assert_eq!(style.visual.text_align, TextAlign::Right);
}

#[test]
fn compute_style_with_parent_inherits_only_inherited_properties() {
    use crate::style::{Color, Spacing, Style};

    let stylesheet = crate::style::parse_css("Text { margin: 2; }").unwrap();
    let mut resolver = StyleResolver::new(&stylesheet);

    let dom_id = DomId::new(1);
    let node = DomNode::new(dom_id, WidgetMeta::new("Text"));
    let get_node = |_: DomId| -> Option<&DomNode> { None };

    let mut parent_style = Style::default();
    parent_style.visual.color = Color::hex(0xff0000);
    parent_style.spacing.padding = Spacing::all(3);

    let style = resolver.compute_style_with_parent(&node, Some(&parent_style), get_node);
    // Color is inherited, padding is not, and the node's own rule applies
    assert_eq!(style.visual.color, Color::hex(0xff0000));
    assert_eq!(style.spacing.padding, Style::default().spacing.padding);
    assert_eq!(style.spacing.margin, Spacing::all(2));

    // With no parent the color is the default, and the rule still applies
    let style = resolver.compute_style_with_parent(&node, None, get_node);
    assert_eq!(style.visual.color, Style::default().visual.color);
    assert_eq!(style.spacing.margin, Spacing::all(2));
}
