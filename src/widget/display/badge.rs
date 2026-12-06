//! Badge widget for labels and status indicators

use crate::render::{Cell, Modifier};
use crate::style::Color;
use crate::widget::theme::DARK_GRAY;
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};

/// Badge variant/color preset
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    /// Default/neutral (gray)
    #[default]
    Default,
    /// Primary (blue)
    Primary,
    /// Success (green)
    Success,
    /// Warning (yellow/orange)
    Warning,
    /// Error/Danger (red)
    Error,
    /// Info (cyan)
    Info,
}

impl BadgeVariant {
    /// Get colors for this variant (bg, fg)
    pub fn colors(&self) -> (Color, Color) {
        match self {
            BadgeVariant::Default => (DARK_GRAY, Color::WHITE),
            BadgeVariant::Primary => (Color::rgb(50, 100, 200), Color::WHITE),
            BadgeVariant::Success => (Color::rgb(40, 160, 80), Color::WHITE),
            BadgeVariant::Warning => (Color::rgb(200, 150, 40), Color::BLACK),
            BadgeVariant::Error => (Color::rgb(200, 60, 60), Color::WHITE),
            BadgeVariant::Info => (Color::rgb(60, 160, 180), Color::WHITE),
        }
    }
}

/// Badge shape
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeShape {
    /// Rounded with space padding (default)
    #[default]
    Rounded,
    /// Square/rectangular
    Square,
    /// Pill shape (extra rounded)
    Pill,
    /// Dot indicator
    Dot,
}

/// A badge widget for labels, counts, and status indicators
///
/// # Example
///
/// ```rust
/// use revue::prelude::*;
///
/// let row = hstack()
///     .child(text("Messages"))
///     .child(badge("5").primary());
///
/// let mut buffer = Buffer::new(11, 1);
/// row.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 11, 1)));
/// let line: String = (0..11).map(|x| buffer.get(x, 0).unwrap().symbol).collect();
/// assert_eq!(line, "Messages 5 ");
/// // The badge is padded on its colored background
/// assert_eq!(buffer.get(8, 0).unwrap().bg, Some(BadgeVariant::Primary.colors().0));
/// ```
#[derive(Clone)]
pub struct Badge {
    /// Content text
    text: String,
    /// Variant
    variant: BadgeVariant,
    /// Shape
    shape: BadgeShape,
    /// Custom background color
    bg_color: Option<Color>,
    /// Custom foreground color
    fg_color: Option<Color>,
    /// Bold text
    bold: bool,
    /// Max width (0 = auto)
    max_width: u16,
    props: WidgetProps,
}

impl Badge {
    /// Create a new badge
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::Default,
            shape: BadgeShape::Rounded,
            bg_color: None,
            fg_color: None,
            bold: false,
            max_width: 0,
            props: WidgetProps::new(),
        }
    }

    /// Create a dot badge (status indicator)
    pub fn dot() -> Self {
        Self {
            text: String::new(),
            variant: BadgeVariant::Default,
            shape: BadgeShape::Dot,
            bg_color: None,
            fg_color: None,
            bold: false,
            max_width: 0,
            props: WidgetProps::new(),
        }
    }

    /// Set variant
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set shape
    pub fn shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    /// Primary variant shorthand
    pub fn primary(mut self) -> Self {
        self.variant = BadgeVariant::Primary;
        self
    }

    /// Success variant shorthand
    pub fn success(mut self) -> Self {
        self.variant = BadgeVariant::Success;
        self
    }

    /// Warning variant shorthand
    pub fn warning(mut self) -> Self {
        self.variant = BadgeVariant::Warning;
        self
    }

    /// Error variant shorthand
    pub fn error(mut self) -> Self {
        self.variant = BadgeVariant::Error;
        self
    }

    /// Info variant shorthand
    pub fn info(mut self) -> Self {
        self.variant = BadgeVariant::Info;
        self
    }

    /// Pill shape shorthand
    pub fn pill(mut self) -> Self {
        self.shape = BadgeShape::Pill;
        self
    }

    /// Square shape shorthand
    pub fn square(mut self) -> Self {
        self.shape = BadgeShape::Square;
        self
    }

    /// Set custom background color
    pub fn bg(mut self, color: Color) -> Self {
        self.bg_color = Some(color);
        self
    }

    /// Set custom foreground color
    pub fn fg(mut self, color: Color) -> Self {
        self.fg_color = Some(color);
        self
    }

    /// Set custom colors
    pub fn colors(mut self, bg: Color, fg: Color) -> Self {
        self.bg_color = Some(bg);
        self.fg_color = Some(fg);
        self
    }

    /// Make text bold
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Set max width
    pub fn max_width(mut self, width: u16) -> Self {
        self.max_width = width;
        self
    }

    /// Blank columns each side of the text.
    fn padding(&self) -> u16 {
        match self.shape {
            BadgeShape::Pill => 2,
            _ => 1,
        }
    }

    /// The columns `render` paints given room: one for a dot, else the text
    /// and its padding, capped at `max_width` when one is set.
    fn natural_width(&self) -> u16 {
        if self.shape == BadgeShape::Dot {
            return 1;
        }
        let text = crate::utils::unicode::display_width_u16(&self.text);
        let total = text.saturating_add(self.padding() * 2);
        if self.max_width > 0 {
            total.min(self.max_width)
        } else {
            total
        }
    }

    /// Get effective colors
    /// The colors to paint with: the builder's if it named any, else the
    /// stylesheet's, else the variant's.
    fn effective_colors(&self, ctx: &RenderContext) -> (Color, Color) {
        let (default_bg, default_fg) = self.variant.colors();
        (
            self.bg_color
                .unwrap_or_else(|| ctx.css_background(default_bg)),
            self.fg_color.unwrap_or_else(|| ctx.css_color(default_fg)),
        )
    }
}

impl Default for Badge {
    fn default() -> Self {
        Self::new("")
    }
}

impl View for Badge {
    /// One row: a dot is one column; otherwise the text and its padding, no
    /// wider than [`max_width`](Badge::max_width).
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        Some((self.natural_width().min(max_width), 1.min(max_height)))
    }

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let (bg, fg) = self.effective_colors(ctx);

        match self.shape {
            BadgeShape::Dot => {
                // Just a colored dot
                let mut cell = Cell::new('●');
                cell.fg = Some(bg); // Use bg color as the dot color
                ctx.set(0, 0, cell);
            }
            BadgeShape::Rounded | BadgeShape::Square | BadgeShape::Pill => {
                let padding = self.padding();
                let width = self.natural_width().min(area.width);

                let bold = self.bold;
                let make_cell = |ch: char| {
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(fg);
                    cell.bg = Some(bg);
                    if bold {
                        cell.modifier |= Modifier::BOLD;
                    }
                    cell
                };

                // Background across the whole badge, then the text over it by
                // terminal columns, so a wide glyph keeps both of its cells.
                for i in 0..width {
                    ctx.set(i, 0, make_cell(' '));
                }
                ctx.put_str_with(
                    padding,
                    0,
                    &self.text,
                    width.saturating_sub(padding),
                    make_cell,
                );
            }
        }
    }

    crate::impl_view_meta!("Badge");
}

/// Create a new badge
pub fn badge(text: impl Into<String>) -> Badge {
    Badge::new(text)
}

/// Create a dot badge
pub fn dot_badge() -> Badge {
    Badge::dot()
}

impl_styled_view!(Badge);
impl_props_builders!(Badge);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::render::Buffer;

    #[test]
    fn test_badge_new() {
        let b = Badge::new("v1.0");
        assert_eq!(b.text, "v1.0");
    }

    #[test]
    fn test_badge_dot() {
        let b = Badge::dot();
        assert_eq!(b.shape, BadgeShape::Dot);
    }

    #[test]
    fn test_badge_variants() {
        let b = Badge::new("OK").primary();
        assert_eq!(b.variant, BadgeVariant::Primary);

        let b = Badge::new("OK").success();
        assert_eq!(b.variant, BadgeVariant::Success);

        let b = Badge::new("ERR").error();
        assert_eq!(b.variant, BadgeVariant::Error);

        let b = Badge::new("!").warning();
        assert_eq!(b.variant, BadgeVariant::Warning);
    }

    #[test]
    fn test_badge_shapes() {
        let _ = Badge::new("X").shape(BadgeShape::Rounded);
        let _ = Badge::new("X").shape(BadgeShape::Square);
        let _ = Badge::new("X").shape(BadgeShape::Pill);
    }

    #[test]
    fn test_badge_render_no_panic() {
        let mut buf = Buffer::new(15, 1);
        let area = Rect::new(0, 0, 15, 1);
        let mut ctx = RenderContext::new(&mut buf, area);
        let b = Badge::new("Status").success();
        b.render(&mut ctx);
    }

    #[test]
    fn test_badge_helpers() {
        let b = badge("test");
        assert_eq!(b.text, "test");
        let d = dot_badge();
        assert_eq!(d.shape, BadgeShape::Dot);
    }
}
