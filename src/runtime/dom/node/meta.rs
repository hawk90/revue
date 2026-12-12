//! What a widget tells the DOM about itself

use super::WidgetKey;
use std::collections::HashSet;

/// Widget metadata for CSS matching
#[derive(Debug, Clone, Default)]
pub struct WidgetMeta {
    /// Widget type name (e.g., "Button", "Input", "Text")
    pub widget_type: String,
    /// Element ID (unique identifier, e.g., "submit-btn")
    pub id: Option<String>,
    /// CSS classes (e.g., ["primary", "large"])
    pub classes: HashSet<String>,
    /// Reconciliation key - see [`WidgetKey`].
    ///
    /// `None` means the widget's identity is positional, which is the
    /// pre-existing behavior.
    pub key: Option<WidgetKey>,
    /// Can this kind of widget hold keyboard focus?
    ///
    /// A property of the widget *type*, not of the moment - `Button` is
    /// focusable, `Text` is not, and that does not change frame to frame.
    /// Whether a particular node can be focused *right now* additionally
    /// depends on its [`NodeState::disabled`](super::NodeState::disabled), the same split HTML makes
    /// between a `<button>` and a `<button disabled>`.
    ///
    /// Defaults to `false`, so a widget that says nothing stays unfocusable.
    pub focusable: bool,
    /// Has the application declared this widget disabled?
    ///
    /// Unlike [`NodeState::focused`](super::NodeState::focused) and [`NodeState::hovered`](super::NodeState::hovered), which the
    /// runtime *discovers*, this is *declared* by the view - the same split
    /// HTML makes between the `disabled` attribute and the `:focus`
    /// pseudo-class. So it travels with the widget's description of itself and
    /// is copied onto the node, rather than being written by an event.
    pub disabled: bool,
    /// Is this widget checked right now - a ticked `Checkbox`, a `Switch`
    /// that is on?
    ///
    /// Declared, like [`disabled`](Self::disabled), and copied onto
    /// [`NodeState::checked`](super::NodeState::checked), which is what `:checked` and `[checked]` match.
    pub checked: bool,
    /// Is this widget selected right now - a `Tag` marked selected?
    ///
    /// Declared, like [`disabled`](Self::disabled), and copied onto
    /// [`NodeState::selected`](super::NodeState::selected), which is what `:selected` and `[selected]`
    /// match. Rows a widget draws inside itself (a `List` item, a table row)
    /// are not nodes, so their selection does not reach this.
    pub selected: bool,
    /// Does this widget hold keyboard focus inside itself right now?
    ///
    /// While it is `true`, Tab and clicks only give focus to nodes inside this
    /// one, the way a browser treats everything behind an open `<dialog>` as
    /// inert. It describes the moment, not the type: an open modal is a scope
    /// and a closed one is not.
    pub focus_scope: bool,
}

impl WidgetMeta {
    /// Whether `other` holds the same meta, the widget type aside: what
    /// reconciliation copies onto a node it keeps
    pub(crate) fn same_apart_from_type(&self, other: &WidgetMeta) -> bool {
        self.id == other.id
            && self.classes == other.classes
            && self.key == other.key
            // Static per widget type, so it only differs when the node is
            // being replaced rather than updated, but that case must copy it
            && self.focusable == other.focusable
            // These change frame to frame: a form disables its submit button
            // while it validates, a checkbox is ticked, a tag is picked, a
            // modal opens and closes
            && self.disabled == other.disabled
            && self.checked == other.checked
            && self.selected == other.selected
            && self.focus_scope == other.focus_scope
    }

    /// Create new widget metadata
    pub fn new(widget_type: impl Into<String>) -> Self {
        Self {
            widget_type: widget_type.into(),
            id: None,
            classes: HashSet::new(),
            key: None,
            focusable: false,
            disabled: false,
            checked: false,
            selected: false,
            focus_scope: false,
        }
    }

    /// Mark this widget type as able to hold keyboard focus.
    pub fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }

    /// Declare this widget disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Declare whether this widget is checked.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Declare whether this widget is selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Declare whether this widget keeps keyboard focus inside itself.
    pub fn focus_scope(mut self, focus_scope: bool) -> Self {
        self.focus_scope = focus_scope;
        self
    }

    /// Set the reconciliation key.
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Set element ID
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Add a CSS class
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.classes.insert(class.into());
        self
    }

    /// Add multiple CSS classes
    pub fn classes<I, S>(mut self, classes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for class in classes {
            self.classes.insert(class.into());
        }
        self
    }

    /// Check if has a class
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.contains(class)
    }
}
