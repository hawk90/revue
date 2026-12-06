//! Error boundary widget for catching panics in child rendering
//!
//! Unlike crash propagation, ErrorBoundary catches panics during `render()` and
//! displays a fallback UI instead of crashing the application.
//!
//! # Example
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{error_boundary, ErrorBoundary};
//!
//! // Basic error boundary: a panic in the child shows a default message
//! ErrorBoundary::new()
//!     .child(Text::new("fine"));
//!
//! // With custom fallback
//! let ui = error_boundary()
//!     .child(Text::new("fine"))
//!     .fallback(text("Something went wrong").fg(Color::RED));
//! assert!(!ui.has_error());
//! ```

use std::cell::RefCell;
use std::panic;

use crate::render::Cell;
use crate::style::Color;
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};

/// Error boundary that catches panics during child rendering
///
/// Wraps a child widget and catches panics during `render()`,
/// displaying a fallback UI instead of crashing the application.
///
/// # Example
///
/// ```rust
/// use revue::prelude::*;
/// use revue::widget::ErrorBoundary;
///
/// struct Broken;
/// impl View for Broken {
///     fn render(&self, _ctx: &mut RenderContext) {
///         panic!("bad data");
///     }
/// }
///
/// let safe_ui = ErrorBoundary::new()
///     .child(Broken)
///     .fallback(text("Something went wrong").fg(Color::RED));
///
/// let mut buffer = revue::render::Buffer::new(20, 1);
/// safe_ui.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 1)));
/// assert!(safe_ui.has_error());
/// assert_eq!(buffer.get(0, 0).map(|c| c.symbol), Some('S'));
/// ```
pub struct ErrorBoundary {
    child: Option<Box<dyn View>>,
    fallback: Option<Box<dyn View>>,
    has_error: std::cell::Cell<bool>,
    error_message: RefCell<Option<String>>,
    props: WidgetProps,
}

impl ErrorBoundary {
    /// Create a new error boundary
    pub fn new() -> Self {
        Self {
            child: None,
            fallback: None,
            has_error: std::cell::Cell::new(false),
            error_message: RefCell::new(None),
            props: WidgetProps::new(),
        }
    }

    /// Set the child widget to protect
    pub fn child<V: View + 'static>(mut self, child: V) -> Self {
        self.child = Some(Box::new(child));
        self
    }

    /// Set a custom fallback widget to show on error
    pub fn fallback<V: View + 'static>(mut self, fallback: V) -> Self {
        self.fallback = Some(Box::new(fallback));
        self
    }

    /// Reset the error state, allowing the child to render again
    pub fn reset(&self) {
        self.has_error.set(false);
        *self.error_message.borrow_mut() = None;
    }

    /// Check if an error has occurred
    pub fn has_error(&self) -> bool {
        self.has_error.get()
    }

    /// Get the error message, if any
    pub fn error_message(&self) -> Option<String> {
        self.error_message.borrow().clone()
    }

    /// Render the default fallback (red-bordered error box)
    fn render_default_fallback(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width < 4 || area.height < 3 {
            return;
        }

        // A boundary has one state, so a rule naming it targets the whole node
        // and the author outranks the widget's red.
        let border_color = ctx
            .css_border_or_text_color()
            .unwrap_or(Color::rgb(200, 60, 60));
        let text_color = ctx.css_color(Color::rgb(200, 60, 60));
        let dim_color = Color::rgb(140, 60, 60);

        // Draw top and bottom borders
        for x in 0..area.width {
            ctx.set(x, 0, Cell::new('─').fg(border_color));
            ctx.set(x, area.height - 1, Cell::new('─').fg(border_color));
        }
        // Draw left and right borders
        for y in 0..area.height {
            ctx.set(0, y, Cell::new('│').fg(border_color));
            ctx.set(area.width - 1, y, Cell::new('│').fg(border_color));
        }
        // Corners
        ctx.set(0, 0, Cell::new('┌').fg(border_color));
        ctx.set(area.width - 1, 0, Cell::new('┐').fg(border_color));
        ctx.set(0, area.height - 1, Cell::new('└').fg(border_color));
        ctx.set(
            area.width - 1,
            area.height - 1,
            Cell::new('┘').fg(border_color),
        );

        // Title
        let title = " Error ";
        let title_x: u16 = 2;
        let mut dx: u16 = 0;
        for ch in title.chars() {
            let cw = crate::utils::char_width(ch) as u16;
            let x = title_x + dx;
            if x < area.width - 1 {
                ctx.set(x, 0, Cell::new(ch).fg(text_color));
            }
            dx += cw;
        }

        // Error message
        let msg = self.error_message.borrow();
        let display_msg = msg.as_deref().unwrap_or("A rendering error occurred");
        let inner_width = (area.width.saturating_sub(4)) as usize;
        let truncated = crate::utils::truncate_to_width(display_msg, inner_width);
        let msg_y: u16 = 1;
        let mut dx: u16 = 0;
        for ch in truncated.chars() {
            let cw = crate::utils::char_width(ch) as u16;
            let x = 2 + dx;
            if x < area.width - 1 {
                ctx.set(x, msg_y, Cell::new(ch).fg(dim_color).dim());
            }
            dx += cw;
        }
    }
}

impl Default for ErrorBoundary {
    fn default() -> Self {
        Self::new()
    }
}

impl View for ErrorBoundary {
    crate::impl_view_meta!("ErrorBoundary");

    /// Whatever it is showing measures: the child, or after a panic the
    /// fallback. The built-in fallback message fills.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let shown = if self.has_error.get() {
            self.fallback.as_ref()
        } else {
            self.child.as_ref()
        };
        shown?.measure(max_width, max_height)
    }

    /// Whatever it is showing fills, as with [`measure`](View::measure).
    fn fills(&self) -> crate::widget::Fill {
        let shown = if self.has_error.get() {
            self.fallback.as_ref()
        } else {
            self.child.as_ref()
        };
        shown.map_or(crate::widget::Fill::NONE, |v| v.fills())
    }

    /// What whatever it is showing asks for, as with [`measure`](View::measure).
    fn min_size(&self) -> (u16, u16) {
        let shown = if self.has_error.get() {
            self.fallback.as_ref()
        } else {
            self.child.as_ref()
        };
        shown.map_or((0, 0), |v| v.min_size())
    }

    /// What whatever it is showing holds, as with [`measure`](View::measure).
    fn held_size(&self) -> (u16, u16) {
        let shown = if self.has_error.get() {
            self.fallback.as_ref()
        } else {
            self.child.as_ref()
        };
        shown.map_or((0, 0), |v| v.held_size())
    }

    fn render(&self, ctx: &mut RenderContext) {
        // If already in error state, show fallback
        if self.has_error.get() {
            if let Some(ref fallback) = self.fallback {
                fallback.render(ctx);
            } else {
                self.render_default_fallback(ctx);
            }
            return;
        }

        // Try rendering child with panic catch
        if let Some(ref child) = self.child {
            // A panic inside the child skips the code that restores the
            // buffer's clip and a constrained `ctx.area`; put both back
            // before drawing the fallback.
            let clip = ctx.buffer.clip();
            let area = ctx.area;
            let result = crate::render::catch_panic(panic::AssertUnwindSafe(|| {
                child.render(ctx);
            }));

            if let Err(panic_info) = result {
                ctx.buffer.replace_clip(clip);
                ctx.area = area;
                self.has_error.set(true);
                let msg = if let Some(s) = panic_info.downcast_ref::<&str>() {
                    s.to_string()
                } else if let Some(s) = panic_info.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "Unknown panic".to_string()
                };
                *self.error_message.borrow_mut() = Some(msg);

                // Render fallback
                if let Some(ref fallback) = self.fallback {
                    fallback.render(ctx);
                } else {
                    self.render_default_fallback(ctx);
                }
            }
        }
    }
}

impl_styled_view!(ErrorBoundary);
impl_props_builders!(ErrorBoundary);

/// Create an error boundary widget
pub fn error_boundary() -> ErrorBoundary {
    ErrorBoundary::new()
}
