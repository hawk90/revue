//! Spinner widget for loading states

use crate::render::Cell;
use crate::style::Color;
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};

/// Spinner animation style
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpinnerStyle {
    /// Dots: ⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏
    #[default]
    Dots,
    /// Line: |/-\
    Line,
    /// Circle: ◐◓◑◒
    Circle,
    /// Arrow: ←↖↑↗→↘↓↙
    Arrow,
    /// Box: ▖▘▝▗
    Box,
    /// Bounce: ⠁⠂⠄⠂
    Bounce,
}

impl SpinnerStyle {
    /// Get the animation frames for this spinner style
    pub fn frames(&self) -> &'static [&'static str] {
        match self {
            SpinnerStyle::Dots => &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            SpinnerStyle::Line => &["|", "/", "-", "\\"],
            SpinnerStyle::Circle => &["◐", "◓", "◑", "◒"],
            SpinnerStyle::Arrow => &["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"],
            SpinnerStyle::Box => &["▖", "▘", "▝", "▗"],
            SpinnerStyle::Bounce => &["⠁", "⠂", "⠄", "⠂"],
        }
    }
}

/// A spinner widget for loading states
#[derive(Clone)]
pub struct Spinner {
    style: SpinnerStyle,
    frame: usize,
    label: Option<String>,
    fg: Option<Color>,
    props: WidgetProps,
}

impl Spinner {
    /// Create a new spinner
    pub fn new() -> Self {
        Self {
            style: SpinnerStyle::default(),
            frame: 0,
            label: None,
            // `None` means "the builder said nothing", which is what lets a
            // stylesheet fill it in. The cyan default is applied at paint time.
            fg: None,
            props: WidgetProps::new(),
        }
    }

    /// Set spinner style
    pub fn style(mut self, style: SpinnerStyle) -> Self {
        self.style = style;
        self
    }

    /// Set label text (shown after spinner)
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set spinner color
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Get current frame index
    pub fn frame(&self) -> usize {
        self.frame
    }

    /// Advance to next frame
    pub fn tick(&mut self) {
        let frames = self.style.frames();
        self.frame = (self.frame + 1) % frames.len();
    }

    /// Reset to first frame
    pub fn reset(&mut self) {
        self.frame = 0;
    }

    /// Set specific frame
    pub fn set_frame(&mut self, frame: usize) {
        let frames = self.style.frames();
        self.frame = frame % frames.len();
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl View for Spinner {
    /// One row: the spinner glyph, then a space and the label if there is one.
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        let label = self.label.as_deref().map_or(0, |l| {
            crate::utils::unicode::display_width(l).saturating_add(1)
        });
        let width = (1 + label).min(u16::MAX as usize) as u16;
        Some((width.min(max_width), 1.min(max_height)))
    }

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width == 0 || area.height == 0 {
            return;
        }

        let frames = self.style.frames();
        // Reduced motion holds the first frame
        let frame = if crate::utils::prefers_reduced_motion() {
            0
        } else {
            self.frame
        };
        let current_frame = frames[frame % frames.len()];

        // Render spinner character (get first char from frame string)
        if let Some(ch) = current_frame.chars().next() {
            let mut cell = Cell::new(ch);
            // Builder first, then the stylesheet, then the widget's own default.
            cell.fg = Some(self.fg.unwrap_or_else(|| ctx.css_color(Color::CYAN)));
            ctx.set(0, 0, cell);
        }

        // Render label if present, after a space, by terminal columns
        if let Some(ref label) = self.label {
            ctx.put_str_with(2, 0, label, area.width, Cell::new);
        }
    }

    crate::impl_view_meta!("Spinner");
}

impl_styled_view!(Spinner);
impl_props_builders!(Spinner);

/// Helper function to create a spinner
pub fn spinner() -> Spinner {
    Spinner::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::render::Buffer;

    #[test]
    fn test_spinner_new() {
        let s = Spinner::new();
        assert_eq!(s.frame(), 0);
    }

    #[test]
    fn test_spinner_tick() {
        let mut s = Spinner::new();
        s.tick();
        assert_eq!(s.frame(), 1);
        s.tick();
        assert_eq!(s.frame(), 2);
    }

    #[test]
    fn test_spinner_reset() {
        let mut s = Spinner::new();
        s.tick();
        s.tick();
        s.reset();
        assert_eq!(s.frame(), 0);
    }

    #[test]
    fn test_spinner_styles() {
        let _ = Spinner::new().style(SpinnerStyle::Dots);
        let _ = Spinner::new().style(SpinnerStyle::Line);
        let _ = Spinner::new().style(SpinnerStyle::Bounce);
    }

    #[test]
    fn test_spinner_render_no_panic() {
        let mut buf = Buffer::new(10, 1);
        let area = Rect::new(0, 0, 10, 1);
        let mut ctx = RenderContext::new(&mut buf, area);
        let s = Spinner::new().label("Loading...");
        s.render(&mut ctx);
    }

    #[test]
    fn test_spinner_helper() {
        let s = spinner();
        assert_eq!(s.frame(), 0);
    }
}
