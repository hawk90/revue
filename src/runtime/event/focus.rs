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

use crate::layout::Rect;
use std::collections::HashSet;

/// Widget identifier for focus tracking
pub type WidgetId = u64;

/// Direction for 2D navigation
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Navigate upward
    Up,
    /// Navigate downward
    Down,
    /// Navigate left
    Left,
    /// Navigate right
    Right,
}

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

    // ─────────────────────────────────────────────────────────────────────────
    // 2D Navigation
    // ─────────────────────────────────────────────────────────────────────────

    /// Move focus in a direction (arrow key navigation)
    pub fn move_focus(&mut self, direction: Direction) -> bool {
        let current_idx = match self.current {
            Some(idx) => idx,
            None => return false,
        };

        let current_pos = match self.widgets.get(current_idx).and_then(|w| w.position) {
            Some(pos) => pos,
            None => return false, // No position, can't do 2D nav
        };

        let ids = self.focusable_ids();
        // Convert to HashSet for O(1) lookup (prevents O(n²) complexity)
        let focusable_set: HashSet<WidgetId> = ids.iter().copied().collect();

        let current_id = self.widgets[current_idx].id;

        let candidates: Vec<_> = self
            .widgets
            .iter()
            .filter(|w| focusable_set.contains(&w.id)) // O(1) lookup now
            .filter(|w| w.id != current_id)
            .filter_map(|w| w.position.map(|p| (w.id, p)))
            .filter(|(_, pos)| match direction {
                Direction::Up => pos.1 < current_pos.1,
                Direction::Down => pos.1 > current_pos.1,
                Direction::Left => pos.0 < current_pos.0,
                Direction::Right => pos.0 > current_pos.0,
            })
            .collect();

        if candidates.is_empty() {
            return false;
        }

        // Find closest widget in that direction
        let closest = candidates.into_iter().min_by_key(|(_, pos)| {
            let dx = (pos.0 as i32 - current_pos.0 as i32).abs();
            let dy = (pos.1 as i32 - current_pos.1 as i32).abs();
            // Weight primary direction more
            match direction {
                Direction::Up | Direction::Down => dy * 2 + dx,
                Direction::Left | Direction::Right => dx * 2 + dy,
            }
        });

        if let Some((id, _)) = closest {
            self.focus(id);
            true
        } else {
            false
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Focus Trapping (for modals)
    // ─────────────────────────────────────────────────────────────────────────

    /// Start trapping focus within a container
    ///
    /// All widgets registered as trapped will be the only ones focusable.
    /// Saves current focus for later restoration.
    pub fn trap_focus(&mut self, container_id: WidgetId) {
        // Save current focus before trapping
        self.saved_focus = self.current();
        self.trap = Some(container_id);
        self.trapped_ids.clear();
        self.trap_loops = true;
    }

    /// Start trapping focus with initial focus target
    pub fn trap_focus_with_initial(&mut self, container_id: WidgetId, initial_focus: WidgetId) {
        self.trap_focus(container_id);
        self.focus(initial_focus);
    }

    /// Add a widget to the trapped focus group
    pub fn add_to_trap(&mut self, id: WidgetId) {
        if self.trap.is_some() && !self.trapped_ids.contains(&id) {
            self.trapped_ids.push(id);
        }
    }

    /// Release focus trap and optionally restore previous focus
    pub fn release_trap(&mut self) {
        self.trap = None;
        self.trapped_ids.clear();
        self.trap_loops = true;
    }

    /// Release focus trap and restore previous focus
    pub fn release_trap_and_restore(&mut self) {
        let saved = self.saved_focus.take();
        self.release_trap();
        if let Some(id) = saved {
            self.focus(id);
        }
    }

    /// Check if focus is currently trapped
    pub fn is_trapped(&self) -> bool {
        self.trap.is_some()
    }

    /// Get the trap container ID
    pub fn trap_container(&self) -> Option<WidgetId> {
        self.trap
    }

    /// Get the saved focus (for manual restoration)
    pub fn saved_focus(&self) -> Option<WidgetId> {
        self.saved_focus
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Nested Focus Traps (for nested modals/dialogs)
    // ─────────────────────────────────────────────────────────────────────────

    /// Push a new focus trap (supports nesting)
    pub fn push_trap(&mut self, container_id: WidgetId, children: &[WidgetId]) {
        // Save current state
        let state = TrapState {
            container_id: self.trap,
            trapped_ids: self.trapped_ids.clone(),
            previous_focus: self.current(),
            loop_focus: self.trap_loops,
        };
        self.trap_stack.push(state);

        // Set new trap
        self.trap = Some(container_id);
        self.trapped_ids = children.to_vec();
        self.trap_loops = true;

        // Focus first child if any
        if let Some(&first) = children.first() {
            self.focus(first);
        }
    }

    /// Pop and restore the previous focus trap
    pub fn pop_trap(&mut self) -> bool {
        if let Some(state) = self.trap_stack.pop() {
            // Restore previous trap state
            self.trap = state.container_id;
            self.trapped_ids = state.trapped_ids;
            self.trap_loops = state.loop_focus;

            // Restore focus
            if let Some(id) = state.previous_focus {
                self.focus(id);
            }
            true
        } else {
            // No stack, just release current trap
            self.release_trap_and_restore();
            false
        }
    }

    /// Get the trap stack depth
    pub fn trap_depth(&self) -> usize {
        // Stack contains previous states, so depth = stack.len() when trap is active
        if self.trap.is_some() {
            self.trap_stack.len()
        } else {
            0
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// FocusTrap Helper
// ─────────────────────────────────────────────────────────────────────────────

/// Configuration for a focus trap
#[derive(Clone, Debug)]
pub struct FocusTrapConfig {
    /// Whether to restore focus when trap is released
    pub restore_on_release: bool,
    /// Initial focus target (None = first child)
    pub initial_focus: Option<WidgetId>,
    /// Whether Tab wraps from the last child to the first (and Shift+Tab
    /// from the first to the last); when false, focus stops at the ends
    pub loop_focus: bool,
}

impl Default for FocusTrapConfig {
    fn default() -> Self {
        Self {
            restore_on_release: true,
            initial_focus: None,
            loop_focus: true,
        }
    }
}

/// A focus trap helper for modals and dialogs
#[derive(Clone, Debug)]
pub struct FocusTrap {
    /// Container ID
    container_id: WidgetId,
    /// Child widget IDs
    children: Vec<WidgetId>,
    /// Configuration
    config: FocusTrapConfig,
    /// Whether currently active
    active: bool,
}

impl FocusTrap {
    /// Create a new focus trap
    pub fn new(container_id: WidgetId) -> Self {
        Self {
            container_id,
            children: Vec::new(),
            config: FocusTrapConfig::default(),
            active: false,
        }
    }

    /// Add children to the trap
    pub fn with_children(mut self, children: &[WidgetId]) -> Self {
        self.children = children.to_vec();
        self
    }

    /// Add a single child
    pub fn add_child(mut self, id: WidgetId) -> Self {
        if !self.children.contains(&id) {
            self.children.push(id);
        }
        self
    }

    /// Set initial focus target
    pub fn initial_focus(mut self, id: WidgetId) -> Self {
        self.config.initial_focus = Some(id);
        self
    }

    /// Configure focus restoration
    pub fn restore_focus_on_release(mut self, restore: bool) -> Self {
        self.config.restore_on_release = restore;
        self
    }

    /// Configure focus looping
    pub fn loop_focus(mut self, loop_focus: bool) -> Self {
        self.config.loop_focus = loop_focus;
        self
    }

    /// Get the container ID
    pub fn container_id(&self) -> WidgetId {
        self.container_id
    }

    /// Check if trap is active
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Activate the focus trap
    pub fn activate(&mut self, fm: &mut FocusManager) {
        if self.active {
            return;
        }

        fm.push_trap(self.container_id, &self.children);
        fm.set_trap_loop(self.config.loop_focus);

        // Set initial focus
        if let Some(initial) = self.config.initial_focus {
            fm.focus(initial);
        } else if let Some(&first) = self.children.first() {
            fm.focus(first);
        }

        self.active = true;
    }

    /// Deactivate the focus trap
    ///
    /// Focus returns to where it was before [`activate`](Self::activate)
    /// unless [`restore_focus_on_release(false)`](Self::restore_focus_on_release)
    /// was set, in which case it stays where it is.
    pub fn deactivate(&mut self, fm: &mut FocusManager) {
        if !self.active {
            return;
        }

        let current = fm.current;
        fm.pop_trap();
        if !self.config.restore_on_release {
            fm.current = current;
        }
        self.active = false;
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new()
    }
}
