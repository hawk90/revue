//! Focus management with 2D navigation and focus trapping
//!
//! # Focus Trap Example
//!
//! ```rust
//! use revue::event::{FocusManager, FocusTrap};
//!
//! let mut fm = FocusManager::new();
//!
//! // Register some widgets
//! fm.register(1);
//! fm.register(2);
//! fm.register(3);  // Modal content
//! fm.register(4);  // Modal button
//! fm.focus(1);
//!
//! // Create a focus trap for a modal
//! let mut trap = FocusTrap::new(100)
//!     .with_children(&[3, 4])
//!     .initial_focus(3)
//!     .restore_focus_on_release(true);
//!
//! // Activate the trap
//! trap.activate(&mut fm);
//! assert_eq!(fm.current(), Some(3));
//!
//! // ... modal is open, Tab only cycles 3 and 4 ...
//! fm.next();
//! assert_eq!(fm.current(), Some(4));
//! fm.next();
//! assert_eq!(fm.current(), Some(3));
//!
//! // Release the trap (restores previous focus)
//! trap.deactivate(&mut fm);
//! assert_eq!(fm.current(), Some(1));
//! ```

mod spatial;
mod trap;

use crate::layout::Rect;

pub use spatial::Direction;
pub use trap::{FocusTrap, FocusTrapConfig};

/// Widget identifier for focus tracking
pub type WidgetId = u64;

/// Focusable widget info
#[derive(Clone, Debug)]
struct FocusableWidget {
    id: WidgetId,
    /// Position for 2D navigation (center point)
    position: Option<(u16, u16)>,
    /// Full bounds for hit testing
    bounds: Option<Rect>,
}

/// Focus manager for keyboard navigation
pub struct FocusManager {
    /// Widgets in registration order (Tab navigation)
    widgets: Vec<FocusableWidget>,
    /// Current focus index
    current: Option<usize>,
    /// Focus trap container ID (for modals)
    trap: Option<WidgetId>,
    /// Trapped widget IDs (children of trap)
    trapped_ids: Vec<WidgetId>,
    /// Focus state saved before trapping (for restoration)
    saved_focus: Option<WidgetId>,
    /// Stack of nested traps (for nested modals)
    trap_stack: Vec<TrapState>,
    /// Whether Tab wraps around at the ends of the active trap
    trap_loops: bool,
}

/// Saved state for a focus trap
#[derive(Clone, Debug)]
struct TrapState {
    /// Container ID of the trap (None if no trap was active)
    container_id: Option<WidgetId>,
    /// Widget IDs in the trap
    trapped_ids: Vec<WidgetId>,
    /// Focus before this trap was activated
    previous_focus: Option<WidgetId>,
    /// Whether the trap wraps around at its ends
    loop_focus: bool,
}

impl FocusManager {
    /// Create a new focus manager
    pub fn new() -> Self {
        Self {
            widgets: Vec::new(),
            current: None,
            trap: None,
            trapped_ids: Vec::new(),
            saved_focus: None,
            trap_stack: Vec::new(),
            trap_loops: true,
        }
    }

    /// Whether Tab may wrap from the last focusable widget to the first
    fn wraps(&self) -> bool {
        self.trap_loops || self.trap.is_none() || self.trapped_ids.is_empty()
    }

    /// Set whether the active trap wraps around at its ends
    pub(crate) fn set_trap_loop(&mut self, loop_focus: bool) {
        self.trap_loops = loop_focus;
    }

    /// Get the list of focusable IDs (considering trap)
    /// Returns a Cow to avoid unnecessary allocations when not trapped
    fn focusable_ids(&self) -> std::borrow::Cow<'_, [WidgetId]> {
        if self.trap.is_some() && !self.trapped_ids.is_empty() {
            std::borrow::Cow::Borrowed(&self.trapped_ids)
        } else {
            std::borrow::Cow::Owned(self.widgets.iter().map(|w| w.id).collect())
        }
    }

    /// Register a widget in the focus order
    pub fn register(&mut self, id: WidgetId) {
        if !self.widgets.iter().any(|w| w.id == id) {
            self.widgets.push(FocusableWidget {
                id,
                position: None,
                bounds: None,
            });
        }
    }

    /// Register a widget with position for 2D navigation
    pub fn register_with_position(&mut self, id: WidgetId, x: u16, y: u16) {
        self.place(id, (x, y), None);
    }

    /// Register a widget with bounds for 2D navigation
    pub fn register_with_bounds(&mut self, id: WidgetId, bounds: Rect) {
        let center = (bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
        self.place(id, center, Some(bounds));
    }

    /// Put `id` at `position`, registering it if it is new. Bounds, when
    /// given, replace the old ones.
    fn place(&mut self, id: WidgetId, position: (u16, u16), bounds: Option<Rect>) {
        if let Some(widget) = self.widgets.iter_mut().find(|w| w.id == id) {
            widget.position = Some(position);
            if bounds.is_some() {
                widget.bounds = bounds;
            }
        } else {
            self.widgets.push(FocusableWidget {
                id,
                position: Some(position),
                bounds,
            });
        }
    }

    /// Unregister a widget
    pub fn unregister(&mut self, id: WidgetId) {
        if let Some(pos) = self.widgets.iter().position(|w| w.id == id) {
            self.widgets.remove(pos);
            // Adjust current index if needed
            if let Some(current) = self.current {
                if self.widgets.is_empty() {
                    // No more widgets, clear focus
                    self.current = None;
                } else if pos < current {
                    // Removed before current, shift index down
                    self.current = Some(current.saturating_sub(1));
                } else if pos == current {
                    // Removed current widget
                    if current >= self.widgets.len() {
                        // Was at end, move to new last widget
                        self.current = Some(self.widgets.len().saturating_sub(1));
                    }
                    // else: stay at same index (now points to next widget)
                }
            }
            // Remove from trapped list if present
            self.trapped_ids.retain(|&i| i != id);
        }
    }

    /// Get the currently focused widget
    pub fn current(&self) -> Option<WidgetId> {
        self.current
            .and_then(|idx| self.widgets.get(idx).map(|w| w.id))
    }

    /// Move focus to next widget (Tab)
    pub fn next(&mut self) {
        self.step(true);
    }

    /// Move focus to previous widget (Shift+Tab)
    pub fn prev(&mut self) {
        self.step(false);
    }

    /// Move focus one place along the focus order; at an end, wrap around
    /// only if [`wraps`](Self::wraps). With nothing focused, go to the first
    /// (forward) or the last widget.
    fn step(&mut self, forward: bool) {
        let ids = self.focusable_ids();
        let Some(last) = ids.len().checked_sub(1) else {
            return;
        };

        let current_idx = self
            .current()
            .and_then(|id| ids.iter().position(|&i| i == id));

        let target = match current_idx {
            None if forward => 0,
            None => last,
            Some(idx) if forward && idx == last => {
                if self.wraps() {
                    0
                } else {
                    last
                }
            }
            Some(0) if !forward => {
                if self.wraps() {
                    last
                } else {
                    0
                }
            }
            Some(idx) if forward => idx + 1,
            Some(idx) => idx - 1,
        };

        let id = ids[target];
        self.focus(id);
    }

    /// Focus a specific widget
    pub fn focus(&mut self, id: WidgetId) {
        if let Some(idx) = self.widgets.iter().position(|w| w.id == id) {
            self.current = Some(idx);
        }
    }

    /// Check if a widget is focused
    pub fn is_focused(&self, id: WidgetId) -> bool {
        self.current() == Some(id)
    }

    /// Clear focus
    pub fn blur(&mut self) {
        self.current = None;
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new()
    }
}
