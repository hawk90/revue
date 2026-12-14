//! DOM node representation

use super::NodeId;
use crate::style::Style;

mod key;
mod meta;
mod state;

pub use key::WidgetKey;
pub use meta::WidgetMeta;
pub use state::NodeState;

/// DOM node identifier (for parent/child references)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DomId(pub NodeId);

impl DomId {
    /// Create a new DOM ID
    pub fn new(id: NodeId) -> Self {
        Self(id)
    }

    /// Get the inner ID value
    pub fn inner(&self) -> NodeId {
        self.0
    }
}

/// A node in the DOM tree
#[derive(Debug, Clone)]
pub struct DomNode {
    /// Unique node identifier
    pub id: DomId,
    /// Widget metadata
    pub meta: WidgetMeta,
    /// Current state
    pub state: NodeState,
    /// Parent node ID (None for root)
    pub parent: Option<DomId>,
    /// Child node IDs
    pub children: Vec<DomId>,
    /// Computed style (after cascade)
    pub computed_style: Style,
    /// Inline style (highest priority)
    pub inline_style: Option<Style>,
}

impl DomNode {
    /// Create a new DOM node
    pub fn new(id: DomId, meta: WidgetMeta) -> Self {
        Self {
            id,
            // Declared state arrives with the meta; discovered state
            // (`focused`, `hovered`) starts empty and is written by events.
            state: NodeState {
                disabled: meta.disabled,
                checked: meta.checked,
                selected: meta.selected,
                ..NodeState::default()
            },
            meta,
            parent: None,
            children: Vec::new(),
            computed_style: Style::default(),
            inline_style: None,
        }
    }

    /// Get widget type
    pub fn widget_type(&self) -> &str {
        &self.meta.widget_type
    }

    /// Get element ID
    pub fn element_id(&self) -> Option<&str> {
        self.meta.id.as_deref()
    }

    /// Check if node has a class
    pub fn has_class(&self, class: &str) -> bool {
        self.meta.has_class(class)
    }

    /// Get all classes
    pub fn classes(&self) -> impl Iterator<Item = &str> {
        self.meta.classes.iter().map(|s| s.as_str())
    }

    /// Check if this node matches a pseudo-class
    pub fn matches_pseudo(&self, pseudo: &super::PseudoClass) -> bool {
        use super::PseudoClass::*;
        match pseudo {
            Focus => self.state.focused,
            Hover => self.state.hovered,
            Active => self.state.active,
            Disabled => self.state.disabled,
            Enabled => !self.state.disabled,
            Checked => self.state.checked,
            Selected => self.state.selected,
            Empty => self.state.empty,
            FirstChild => self.state.first_child,
            LastChild => self.state.last_child,
            OnlyChild => self.state.only_child,
            NthChild(expr) => expr.matches(self.state.child_index + 1),
            NthLastChild(expr) => {
                let from_end = self.state.sibling_count - self.state.child_index;
                expr.matches(from_end)
            }
            Not(inner) => !self.matches_pseudo(inner),
        }
    }

    /// Set inline style
    pub fn set_inline_style(&mut self, style: Style) {
        self.inline_style = Some(style);
    }

    /// Add a child
    pub fn add_child(&mut self, child_id: DomId) {
        self.children.push(child_id);
    }

    /// Remove a child
    pub fn remove_child(&mut self, child_id: DomId) {
        self.children.retain(|&id| id != child_id);
    }

    /// Check if has children
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }

    /// Get child count
    pub fn child_count(&self) -> usize {
        self.children.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_widget_meta() {
        let meta = WidgetMeta::new("Button")
            .id("submit")
            .class("primary")
            .class("large");

        assert_eq!(meta.widget_type, "Button");
        assert_eq!(meta.id, Some("submit".to_string()));
        assert!(meta.has_class("primary"));
        assert!(meta.has_class("large"));
        assert!(!meta.has_class("small"));
    }

    // =========================================================================
    // WidgetMeta tests
    // =========================================================================

    #[test]
    fn test_widget_meta_new() {
        let meta = WidgetMeta::new("Input");
        assert_eq!(meta.widget_type, "Input");
        assert!(meta.id.is_none());
        assert!(meta.classes.is_empty());
    }

    #[test]
    fn test_widget_meta_classes_iterator() {
        let meta = WidgetMeta::new("Button").classes(vec!["primary", "large", "rounded"]);

        let mut classes: Vec<&str> = meta.classes.iter().map(String::as_str).collect();
        classes.sort_unstable();
        assert_eq!(classes, ["large", "primary", "rounded"]);
    }

    #[test]
    fn test_widget_meta_duplicate_classes() {
        let meta = WidgetMeta::new("Button").class("primary").class("primary"); // Duplicate

        // HashSet deduplicates
        assert_eq!(meta.classes.len(), 1);
    }

    // =========================================================================
    // NodeState tests
    // =========================================================================

    /// focused, hovered, disabled, selected, checked, active, dirty
    fn flags(state: &NodeState) -> [bool; 7] {
        [
            state.focused,
            state.hovered,
            state.disabled,
            state.selected,
            state.checked,
            state.active,
            state.dirty,
        ]
    }

    #[test]
    fn each_node_state_setter_sets_its_own_flag_only() {
        assert_eq!(flags(&NodeState::new()), [false; 7]);
        let setters: [fn(NodeState, bool) -> NodeState; 7] = [
            NodeState::focused,
            NodeState::hovered,
            NodeState::disabled,
            NodeState::selected,
            NodeState::checked,
            NodeState::active,
            NodeState::dirty,
        ];
        for (i, set) in setters.iter().enumerate() {
            let on = set(NodeState::new(), true);
            let mut expected = [false; 7];
            expected[i] = true;
            assert_eq!(flags(&on), expected, "setter {i}");
            // And clears it again
            assert_eq!(flags(&set(on, false)), [false; 7], "setter {i}");
        }
    }

    #[test]
    fn test_node_state_update_position_first() {
        let mut state = NodeState::new();
        state.update_position(0, 5);

        assert_eq!(state.child_index, 0);
        assert_eq!(state.sibling_count, 5);
        assert!(state.first_child);
        assert!(!state.last_child);
        assert!(!state.only_child);
    }

    #[test]
    fn test_node_state_update_position_last() {
        let mut state = NodeState::new();
        state.update_position(4, 5);

        assert_eq!(state.child_index, 4);
        assert!(state.last_child);
        assert!(!state.first_child);
        assert!(!state.only_child);
    }

    #[test]
    fn test_node_state_update_position_only_child() {
        let mut state = NodeState::new();
        state.update_position(0, 1);

        assert!(state.first_child);
        assert!(state.last_child);
        assert!(state.only_child);
    }

    #[test]
    fn test_node_state_update_position_middle() {
        let mut state = NodeState::new();
        state.update_position(2, 5);

        assert!(!state.first_child);
        assert!(!state.last_child);
        assert!(!state.only_child);
    }

    // =========================================================================
    // DomId tests
    // =========================================================================

    #[test]
    fn test_dom_id_new() {
        let id = DomId::new(42);
        assert_eq!(id.inner(), 42);
    }

    // =========================================================================
    // DomNode tests
    // =========================================================================

    #[test]
    fn test_dom_node_new() {
        let meta = WidgetMeta::new("Text");
        let node = DomNode::new(DomId::new(1), meta);

        assert_eq!(node.id.inner(), 1);
        assert_eq!(node.widget_type(), "Text");
        assert!(node.parent.is_none());
        assert!(node.children.is_empty());
    }

    #[test]
    fn test_dom_node_element_id() {
        let meta = WidgetMeta::new("Button").id("submit");
        let node = DomNode::new(DomId::new(1), meta);

        assert_eq!(node.element_id(), Some("submit"));
    }

    #[test]
    fn test_dom_node_element_id_none() {
        let meta = WidgetMeta::new("Button");
        let node = DomNode::new(DomId::new(1), meta);

        assert_eq!(node.element_id(), None);
    }

    #[test]
    fn test_dom_node_has_class() {
        let meta = WidgetMeta::new("Button").class("primary").class("large");
        let node = DomNode::new(DomId::new(1), meta);

        assert!(node.has_class("primary"));
        assert!(node.has_class("large"));
        assert!(!node.has_class("small"));
    }

    #[test]
    fn test_dom_node_classes_iterator() {
        let meta = WidgetMeta::new("Button").class("primary").class("large");
        let node = DomNode::new(DomId::new(1), meta);

        let mut classes: Vec<&str> = node.classes().collect();
        classes.sort_unstable();
        assert_eq!(classes, ["large", "primary"]);
    }

    #[test]
    fn test_dom_node_set_inline_style() {
        let meta = WidgetMeta::new("Button");
        let mut node = DomNode::new(DomId::new(1), meta);

        assert!(node.inline_style.is_none());
        let mut style = Style::default();
        style.visual.opacity = 0.5;
        node.set_inline_style(style);
        assert_eq!(node.inline_style.as_ref().unwrap().visual.opacity, 0.5);
    }

    #[test]
    fn test_dom_node_add_child() {
        let meta = WidgetMeta::new("Container");
        let mut node = DomNode::new(DomId::new(1), meta);

        assert!(!node.has_children());
        assert_eq!(node.child_count(), 0);

        node.add_child(DomId::new(2));
        node.add_child(DomId::new(3));

        assert!(node.has_children());
        assert_eq!(node.child_count(), 2);
        assert_eq!(node.children, vec![DomId::new(2), DomId::new(3)]);
    }

    #[test]
    fn test_dom_node_remove_child() {
        let meta = WidgetMeta::new("Container");
        let mut node = DomNode::new(DomId::new(1), meta);

        node.add_child(DomId::new(2));
        node.add_child(DomId::new(3));
        node.add_child(DomId::new(4));

        node.remove_child(DomId::new(3));

        assert_eq!(node.child_count(), 2);
        assert_eq!(node.children, vec![DomId::new(2), DomId::new(4)]);
    }

    #[test]
    fn test_dom_node_remove_nonexistent_child() {
        let meta = WidgetMeta::new("Container");
        let mut node = DomNode::new(DomId::new(1), meta);

        node.add_child(DomId::new(2));
        node.remove_child(DomId::new(99)); // Non-existent

        assert_eq!(node.children, vec![DomId::new(2)]);
    }

    #[test]
    fn a_default_node_matches_no_state_pseudo_class() {
        use crate::dom::PseudoClass;

        let node = DomNode::new(DomId::new(1), WidgetMeta::new("Button"));
        for pseudo in [
            PseudoClass::Focus,
            PseudoClass::Hover,
            PseudoClass::Active,
            PseudoClass::Disabled,
            PseudoClass::Checked,
            PseudoClass::Selected,
            PseudoClass::Empty,
        ] {
            assert!(!node.matches_pseudo(&pseudo), "{pseudo}");
        }
    }

    #[test]
    fn test_dom_node_matches_pseudo_focus() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Input");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state = NodeState::new().focused(true);

        assert!(node.matches_pseudo(&PseudoClass::Focus));
    }

    #[test]
    fn test_dom_node_matches_pseudo_hover() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Button");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state = NodeState::new().hovered(true);

        assert!(node.matches_pseudo(&PseudoClass::Hover));
    }

    #[test]
    fn test_dom_node_matches_pseudo_disabled() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Button");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state = NodeState::new().disabled(true);

        assert!(node.matches_pseudo(&PseudoClass::Disabled));
        assert!(!node.matches_pseudo(&PseudoClass::Enabled));
    }

    #[test]
    fn test_dom_node_matches_pseudo_enabled() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Button");
        let node = DomNode::new(DomId::new(1), meta);

        assert!(node.matches_pseudo(&PseudoClass::Enabled));
        assert!(!node.matches_pseudo(&PseudoClass::Disabled));
    }

    #[test]
    fn test_dom_node_matches_pseudo_checked() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Checkbox");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state = NodeState::new().checked(true);

        assert!(node.matches_pseudo(&PseudoClass::Checked));
    }

    #[test]
    fn test_dom_node_matches_pseudo_selected() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state = NodeState::new().selected(true);

        assert!(node.matches_pseudo(&PseudoClass::Selected));
    }

    #[test]
    fn test_dom_node_matches_pseudo_first_child() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.update_position(0, 5);

        assert!(node.matches_pseudo(&PseudoClass::FirstChild));
        assert!(!node.matches_pseudo(&PseudoClass::LastChild));
    }

    #[test]
    fn test_dom_node_matches_pseudo_last_child() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.update_position(4, 5);

        assert!(node.matches_pseudo(&PseudoClass::LastChild));
        assert!(!node.matches_pseudo(&PseudoClass::FirstChild));
    }

    #[test]
    fn test_dom_node_matches_pseudo_only_child() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.update_position(0, 1);

        assert!(node.matches_pseudo(&PseudoClass::OnlyChild));
        assert!(node.matches_pseudo(&PseudoClass::FirstChild));
        assert!(node.matches_pseudo(&PseudoClass::LastChild));
    }

    #[test]
    fn test_dom_node_matches_pseudo_nth_child() {
        use crate::dom::{NthExpr, PseudoClass};

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.update_position(2, 5); // 3rd child (0-indexed: 2)

        assert!(node.matches_pseudo(&PseudoClass::NthChild(NthExpr::new(0, 3)))); // 1-indexed
        assert!(!node.matches_pseudo(&PseudoClass::NthChild(NthExpr::new(0, 2))));
    }

    #[test]
    fn test_dom_node_matches_pseudo_nth_last_child() {
        use crate::dom::{NthExpr, PseudoClass};

        let meta = WidgetMeta::new("ListItem");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.update_position(3, 5); // 4th child, 2nd from last

        assert!(node.matches_pseudo(&PseudoClass::NthLastChild(NthExpr::new(0, 2))));
    }

    #[test]
    fn test_dom_node_matches_pseudo_not() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Button");
        let node = DomNode::new(DomId::new(1), meta);

        // Not disabled (node is enabled by default)
        assert!(node.matches_pseudo(&PseudoClass::Not(Box::new(PseudoClass::Disabled))));
        assert!(!node.matches_pseudo(&PseudoClass::Not(Box::new(PseudoClass::Enabled))));
    }

    #[test]
    fn test_dom_node_matches_pseudo_empty() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Container");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.empty = true;

        assert!(node.matches_pseudo(&PseudoClass::Empty));
    }

    #[test]
    fn test_dom_node_matches_pseudo_active() {
        use crate::dom::PseudoClass;

        let meta = WidgetMeta::new("Button");
        let mut node = DomNode::new(DomId::new(1), meta);
        node.state.active = true;

        assert!(node.matches_pseudo(&PseudoClass::Active));
    }
}
