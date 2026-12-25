//! Node state for pseudo-class matching

/// Node state for pseudo-class matching
#[derive(Debug, Clone, Default)]
pub struct NodeState {
    /// Node has keyboard focus
    pub focused: bool,
    /// Mouse is hovering (if mouse support enabled)
    pub hovered: bool,
    /// Node is disabled
    pub disabled: bool,
    /// Node is selected
    pub selected: bool,
    /// Node is checked (for checkboxes, radio buttons)
    pub checked: bool,
    /// Node is active (being pressed). Nothing in revue sets it, so `:active`
    /// never matches
    pub active: bool,
    /// Node is empty (no content). Nothing in revue sets it, so `:empty` never
    /// matches
    pub empty: bool,
    /// Node's content, style or layout is dirty and needs repaint
    pub dirty: bool,
    /// Something below this node is dirty, even if this node is not.
    ///
    /// The style walk stops descending at any node it considers settled, which
    /// is what keeps an unchanged frame from recomputing the whole cascade. Without
    /// this bit "settled" would mean "this node is clean", and a clean root would
    /// hide every stale descendant beneath it - so a class added on frame two
    /// would never restyle anything.
    ///
    /// Set on the ancestors of an invalidated node and cleared as the walk
    /// passes through.
    pub subtree_dirty: bool,
    /// Node is first child of parent
    pub first_child: bool,
    /// Node is last child of parent
    pub last_child: bool,
    /// Node is only child of parent
    pub only_child: bool,
    /// Node index among siblings (0-based)
    pub child_index: usize,
    /// Total sibling count
    pub sibling_count: usize,
}

// Generates the boolean state setters
macro_rules! setter {
    ($($name:ident: $field:ident),* $(,)?) => {
        $(
            #[doc = concat!("Set ", stringify!($field), " state")]
            pub fn $name(mut self, $field: bool) -> Self {
                self.$field = $field;
                self
            }
        )*
    };
}

impl NodeState {
    /// Create a new default state
    pub fn new() -> Self {
        Self::default()
    }

    setter! {
        focused: focused,
        hovered: hovered,
        disabled: disabled,
        selected: selected,
        checked: checked,
        active: active,
        dirty: dirty,
    }

    /// Update positional states based on sibling info
    pub fn update_position(&mut self, index: usize, total: usize) {
        self.child_index = index;
        self.sibling_count = total;
        self.first_child = index == 0;
        self.last_child = index == total.saturating_sub(1);
        self.only_child = total == 1;
    }
}
