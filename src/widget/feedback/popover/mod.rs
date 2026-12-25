//! Popover widget for anchor-positioned interactive overlays
//!
//! Unlike [`Tooltip`](super::Tooltip), a popover handles input: a click on
//! its anchor opens it, and Escape or a click outside closes it. Its content
//! is plain text, and it does not trap focus.
//!
//! # Example
//!
//! ```rust
//! use revue::event::Key;
//! use revue::widget::{popover, Popover, PopoverPosition, PopoverTrigger};
//!
//! // Basic popover
//! Popover::new("Click me for details")
//!     .anchor(10, 5)
//!     .position(PopoverPosition::Bottom);
//!
//! // Interactive popover with trigger
//! let mut menu = popover("Menu content")
//!     .trigger(PopoverTrigger::Click)
//!     .close_on_escape(true)
//!     .close_on_click_outside(true);
//! menu.show();
//! assert!(menu.handle_key(&Key::Escape));
//! assert!(!menu.is_open());
//! ```

mod builders;
mod helper;
mod input;
mod layout;
mod types;
mod view;

use crate::style::Color;
use crate::widget::traits::{WidgetProps, WidgetState};

pub use types::{PopoverArrow, PopoverPosition, PopoverStyle, PopoverTrigger};

pub use helper::popover;

/// A popover widget for interactive overlays
///
/// Popovers show text positioned relative to an anchor point. They can be
/// configured to close on escape or click outside.
#[derive(Clone)]
pub struct Popover {
    /// Content text
    content: String,
    /// Anchor point (x, y)
    anchor: (u16, u16),
    /// Position relative to anchor
    position: PopoverPosition,
    /// Trigger type
    trigger: PopoverTrigger,
    /// Visual style
    popover_style: PopoverStyle,
    /// Arrow style
    arrow: PopoverArrow,
    /// Whether popover is open
    open: bool,
    /// Close on escape key
    close_on_escape: bool,
    /// Close when clicking outside
    close_on_click_outside: bool,
    /// Title (optional)
    title: Option<String>,
    /// Max text width (0 = 40)
    max_width: u16,
    /// Custom border color
    border_color: Option<Color>,
    /// Widget state
    state: WidgetState,
    /// Widget properties
    props: WidgetProps,
}

impl Popover {
    /// Create a new popover with content
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            anchor: (0, 0),
            position: PopoverPosition::Bottom,
            trigger: PopoverTrigger::Click,
            popover_style: PopoverStyle::Default,
            arrow: PopoverArrow::None,
            open: false,
            close_on_escape: true,
            close_on_click_outside: true,
            title: None,
            max_width: 40,
            border_color: None,
            state: WidgetState::new(),
            props: WidgetProps::new(),
        }
    }
}

impl Default for Popover {
    fn default() -> Self {
        Self::new("")
    }
}

crate::impl_styled_view!(Popover);
crate::impl_widget_builders!(Popover);
