//! GradientBox widget for rendering gradient backgrounds
//!
//! Provides a widget that renders colored gradients using block characters,
//! with support for horizontal, vertical, and diagonal gradients.
//!
//! # Animated Gradients
//!
//! The GradientBox supports animated gradients that create a flowing effect:
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::GradientBox;
//! use std::time::Duration;
//!
//! let mut gradient_box = GradientBox::horizontal(Color::BLUE, Color::RED, 40, 10)
//!     .fill_char(' ')  // show the gradient as the cell background
//!     .animate(true)
//!     .speed(1.0);  // Speed of animation (0.0 to 10.0)
//!
//! // In your update loop:
//! let delta_time = Duration::from_millis(500);
//! gradient_box.update_animation(delta_time);
//!
//! // The colors moved: the left edge is no longer pure blue
//! let mut buffer = Buffer::new(40, 10);
//! gradient_box.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 40, 10)));
//! assert_ne!(buffer.get(0, 0).unwrap().bg, Some(Color::BLUE));
//! ```

use crate::render::Cell;
use crate::style::Color;
use crate::utils::gradient::{
    fill_gradient_horizontal, fill_gradient_vertical, Gradient, GradientDirection,
};
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};
use std::time::Duration;

/// Gradient box widget for colored backgrounds
///
/// Renders a rectangular area with a gradient background using block characters.
/// Supports horizontal, vertical, and diagonal gradient directions.
///
/// # Animation
///
/// The widget supports animated gradients that shift colors over time,
/// creating a flowing "colors passing through" effect.
#[derive(Clone)]
pub struct GradientBox {
    /// Gradient to render
    gradient: Gradient,
    /// Gradient direction
    direction: GradientDirection,
    /// Width
    width: u16,
    /// Height
    height: u16,
    /// Character to use for rendering (default: '█' full block)
    fill_char: char,
    /// Whether to use half-block characters for higher resolution
    half_block: bool,
    /// Widget properties
    props: WidgetProps,
    /// Animation offset (0.0 to 1.0) - shifts the gradient over time
    offset: f32,
    /// Animation speed (0.0 = no animation, higher = faster)
    speed: f32,
    /// Whether animation is enabled
    animated: bool,
}

impl GradientBox {
    /// Create a new gradient box
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            gradient: Gradient::default(),
            direction: GradientDirection::ToRight,
            width,
            height,
            fill_char: '█',
            half_block: false,
            props: WidgetProps::new(),
            offset: 0.0,
            speed: 1.0,
            animated: false,
        }
    }

    /// Set the gradient
    pub fn gradient(mut self, gradient: Gradient) -> Self {
        self.gradient = gradient;
        self
    }

    /// Set gradient direction
    pub fn direction(mut self, direction: GradientDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Set fill character (default: '█')
    ///
    /// The gradient stays behind the fill: the full block is drawn in the
    /// gradient color, any other glyph in black or white, whichever reads on
    /// the gradient.
    ///
    /// Common choices:
    /// - '█' - Full block (dense)
    /// - '░' - Light shade (sparse)
    /// - '▒' - Medium shade
    /// - '▓' - Dark shade
    /// - ' ' - Space (transparent)
    pub fn fill_char(mut self, ch: char) -> Self {
        self.fill_char = ch;
        self
    }

    /// Use half-block characters for higher resolution (2x vertical)
    ///
    /// Each cell shows two gradient rows: `▀` in the upper row's color over
    /// the lower row's. The fill character is not used.
    pub fn half_block(mut self, half: bool) -> Self {
        self.half_block = half;
        self
    }

    /// Set dimensions
    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Create a horizontal gradient box (left to right)
    pub fn horizontal(from: Color, to: Color, width: u16, height: u16) -> Self {
        Self::new(width, height)
            .gradient(Gradient::linear(from, to))
            .direction(GradientDirection::ToRight)
    }

    /// Create a vertical gradient box (top to bottom)
    pub fn vertical(from: Color, to: Color, width: u16, height: u16) -> Self {
        Self::new(width, height)
            .gradient(Gradient::linear(from, to))
            .direction(GradientDirection::ToBottom)
    }

    /// Create a diagonal gradient box (top-left to bottom-right)
    pub fn diagonal(from: Color, to: Color, width: u16, height: u16) -> Self {
        Self::new(width, height)
            .gradient(Gradient::linear(from, to))
            .direction(GradientDirection::ToBottomRight)
    }

    /// Enable/disable animation
    ///
    /// When enabled, the gradient will shift over time creating a flowing effect.
    pub fn animate(mut self, enabled: bool) -> Self {
        self.animated = enabled;
        self
    }

    /// Set animation speed
    ///
    /// Speed controls how fast the gradient flows.
    /// - 0.0 = no movement (static)
    /// - 1.0 = normal speed
    /// - 2.0+ = faster animation
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(0.0);
        self
    }

    /// Set animation offset directly
    ///
    /// Use this to manually control the gradient position.
    /// Value is clamped to 0.0-1.0 range.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.clamp(0.0, 1.0);
        self
    }

    /// Update animation state
    ///
    /// Call this in your update loop with the delta time since last frame.
    /// This automatically advances the gradient offset based on speed.
    ///
    /// # Example
    ///
    /// ```rust
    /// use revue::prelude::*;
    /// use revue::widget::GradientBox;
    /// use std::time::Duration;
    ///
    /// struct MyApp {
    ///     gradient_box: GradientBox,
    /// }
    ///
    /// impl MyApp {
    ///     // In your app's update method:
    ///     fn update(&mut self, delta: Duration) {
    ///         self.gradient_box.update_animation(delta);
    ///     }
    /// }
    ///
    /// let mut app = MyApp {
    ///     gradient_box: GradientBox::horizontal(Color::BLUE, Color::RED, 4, 1)
    ///         .fill_char(' ')
    ///         .animate(true),
    /// };
    /// app.update(Duration::from_secs(1));
    /// let mut buffer = Buffer::new(4, 1);
    /// app.gradient_box.render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 4, 1)));
    /// assert_ne!(buffer.get(0, 0).unwrap().bg, Some(Color::BLUE));
    /// ```
    pub fn update_animation(&mut self, delta: Duration) {
        if !self.animated || self.speed <= 0.0 {
            return;
        }

        // Convert delta to seconds and apply speed
        let delta_secs = delta.as_secs_f32();
        // Base speed: complete one full cycle in ~5 seconds at speed 1.0
        let increment = (delta_secs * self.speed / 5.0) % 1.0;
        self.offset = (self.offset + increment) % 1.0;
    }

    /// Reset animation to start position
    pub fn reset_animation(&mut self) {
        self.offset = 0.0;
    }
}

impl Default for GradientBox {
    fn default() -> Self {
        Self::new(10, 5)
    }
}

/// Create a new gradient box widget with default settings
///
/// # Example
///
/// ```rust
/// use revue::prelude::*;
/// use revue::utils::gradient::{Gradient, GradientDirection};
/// use revue::widget::{gradient_box, GradientBox};
///
/// // Basic gradient box
/// let basic = gradient_box(20, 10)
///     .gradient(Gradient::linear(Color::BLUE, Color::RED))
///     .direction(GradientDirection::ToRight);
///
/// // Horizontal gradient
/// let horizontal = GradientBox::horizontal(Color::BLUE, Color::RED, 20, 10);
///
/// // Vertical gradient
/// let vertical = GradientBox::vertical(Color::BLACK, Color::WHITE, 20, 10);
///
/// // Diagonal gradient
/// let diagonal = GradientBox::diagonal(Color::GREEN, Color::YELLOW, 20, 10);
///
/// // Animated gradient (colors flow over time)
/// let mut animated_box = GradientBox::horizontal(Color::BLUE, Color::RED, 40, 10)
///     .animate(true)
///     .speed(1.5);
///
/// // In your update loop:
/// // animated_box.update_animation(delta_time);
///
/// // With a blank fill the gradient is the background: blue on the left,
/// // red on the right
/// let mut buffer = Buffer::new(20, 10);
/// basic.fill_char(' ').render(&mut RenderContext::new(&mut buffer, Rect::new(0, 0, 20, 10)));
/// assert_eq!(buffer.get(0, 0).unwrap().bg, Some(Color::BLUE));
/// assert_eq!(buffer.get(19, 0).unwrap().bg, Some(Color::RED));
/// # let _ = (horizontal, vertical, diagonal, animated_box);
/// ```
pub fn gradient_box(width: u16, height: u16) -> GradientBox {
    GradientBox::new(width, height)
}

impl View for GradientBox {
    fn measure(&self, max_width: u16, max_height: u16) -> Option<(u16, u16)> {
        Some((self.width.min(max_width), self.height.min(max_height)))
    }
    crate::impl_view_meta!("GradientBox");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width < 1 || area.height < 1 {
            return;
        }

        // Clip to area
        let width = self.width.min(area.width);
        let height = self.height.min(area.height);

        if self.half_block {
            self.render_half_block(ctx, width, height);
            return;
        }

        // Render with animation offset if enabled
        if self.animated && self.offset > 0.0 {
            self.render_animated(ctx, width, height);
        } else {
            match self.direction {
                GradientDirection::ToRight | GradientDirection::ToLeft => {
                    fill_gradient_horizontal(
                        &self.gradient,
                        ctx.buffer,
                        area.x,
                        area.y,
                        width,
                        height,
                    );
                }
                GradientDirection::ToBottom | GradientDirection::ToTop => {
                    fill_gradient_vertical(
                        &self.gradient,
                        ctx.buffer,
                        area.x,
                        area.y,
                        width,
                        height,
                    );
                }
                GradientDirection::ToBottomRight
                | GradientDirection::ToTopRight
                | GradientDirection::Angle(_) => {
                    // For diagonal gradients, fill with interpolated colors
                    self.fill_diagonal(ctx, width, height);
                }
            }
        }

        // Apply fill character if specified
        if self.fill_char != ' ' {
            for y in 0..height {
                for x in 0..width {
                    self.fill_cell(ctx, x, y, width, height);
                }
            }
        }
    }
}

impl GradientBox {
    /// Where the gradient is (0.0 - 1.0) at a position, with the animation
    /// offset applied
    fn t_at(&self, x: u16, y: u16, width: u16, height: u16) -> f32 {
        // Normalize position
        let t = match self.direction {
            GradientDirection::ToRight => x as f32 / width.max(1) as f32,
            GradientDirection::ToLeft => 1.0 - (x as f32 / width.max(1) as f32),
            GradientDirection::ToBottom => y as f32 / height.max(1) as f32,
            GradientDirection::ToTop => 1.0 - (y as f32 / height.max(1) as f32),
            _ => {
                // Diagonal - use both x and y
                let t_x = x as f32 / width.max(1) as f32;
                let t_y = y as f32 / height.max(1) as f32;
                (t_x + t_y) / 2.0
            }
        };

        // Apply animation offset if enabled
        if self.animated {
            (t + self.offset) % 1.0
        } else {
            t
        }
    }

    /// Get contrasting color for text at position
    fn get_contrast_color_at(&self, x: u16, y: u16, width: u16, height: u16) -> Color {
        let bg_color = self.gradient.at(self.t_at(x, y, width, height));

        // Calculate luminance
        let luminance =
            (bg_color.r as f32 * 0.299 + bg_color.g as f32 * 0.587 + bg_color.b as f32 * 0.114)
                / 255.0;

        if luminance > 0.5 {
            Color::BLACK
        } else {
            Color::WHITE
        }
    }

    /// Draw the fill character over the gradient already in the cell
    ///
    /// The cell keeps its gradient background. The full block `█` covers
    /// the whole cell with its foreground, so it is drawn in the gradient
    /// color itself; any other glyph is drawn in black or white, whichever
    /// reads on the gradient.
    fn fill_cell(&self, ctx: &mut RenderContext, x: u16, y: u16, width: u16, height: u16) {
        let bg = ctx.get(x, y).and_then(|cell| cell.bg);
        let fg = if self.fill_char == '█' {
            bg.unwrap_or_else(|| self.gradient.at(self.t_at(x, y, width, height)))
        } else {
            self.get_contrast_color_at(x, y, width, height)
        };
        let mut cell = Cell::new(self.fill_char).fg(fg);
        cell.bg = bg;
        ctx.set(x, y, cell);
    }

    /// Two gradient rows per cell: `▀` in the top row's color over the
    /// bottom row's
    fn render_half_block(&self, ctx: &mut RenderContext, width: u16, height: u16) {
        let rows = height.saturating_mul(2);
        for py in 0..height {
            for px in 0..width {
                let top = self.gradient.at(self.t_at(px, py * 2, width, rows));
                let bottom = self.gradient.at(self.t_at(px, py * 2 + 1, width, rows));
                ctx.set(px, py, Cell::new('▀').fg(top).bg(bottom));
            }
        }
    }

    fn fill_diagonal(&self, ctx: &mut RenderContext, width: u16, height: u16) {
        // For diagonal gradients, interpolate along both axes
        for py in 0..height {
            for px in 0..width {
                // Normalize position along diagonal
                let t = (px as f32 / width.max(1) as f32 + py as f32 / height.max(1) as f32) / 2.0;

                let color = self.gradient.at(t);
                ctx.set_bg(px, py, color);
            }
        }
    }

    fn render_animated(&self, ctx: &mut RenderContext, width: u16, height: u16) {
        // Render with animation offset applied
        let offset = self.offset;

        match self.direction {
            GradientDirection::ToRight | GradientDirection::ToLeft => {
                // Horizontal animated gradient
                for py in 0..height {
                    for px in 0..width {
                        // Calculate position with offset
                        let t = ((px as f32 / width.max(1) as f32) + offset) % 1.0;

                        let color = self.gradient.at(t);
                        ctx.set_bg(px, py, color);
                    }
                }
            }
            GradientDirection::ToBottom | GradientDirection::ToTop => {
                // Vertical animated gradient
                for py in 0..height {
                    for px in 0..width {
                        // Calculate position with offset
                        let t = ((py as f32 / height.max(1) as f32) + offset) % 1.0;

                        let color = self.gradient.at(t);
                        ctx.set_bg(px, py, color);
                    }
                }
            }
            GradientDirection::ToBottomRight
            | GradientDirection::ToTopRight
            | GradientDirection::Angle(_) => {
                // Diagonal animated gradient
                for py in 0..height {
                    for px in 0..width {
                        // Calculate position with offset
                        let t = ((px as f32 / width.max(1) as f32
                            + py as f32 / height.max(1) as f32)
                            / 2.0
                            + offset)
                            % 1.0;

                        let color = self.gradient.at(t);
                        ctx.set_bg(px, py, color);
                    }
                }
            }
        }
    }
}

impl_styled_view!(GradientBox);
impl_props_builders!(GradientBox);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Color;

    #[test]
    fn test_gradient_box_creation() {
        let box_widget = GradientBox::horizontal(Color::BLUE, Color::RED, 20, 5);
        assert_eq!(box_widget.width, 20);
        assert_eq!(box_widget.height, 5);
    }

    #[test]
    fn test_gradient_box_vertical() {
        let box_widget = GradientBox::vertical(Color::BLACK, Color::WHITE, 10, 10);
        assert_eq!(box_widget.direction, GradientDirection::ToBottom);
    }

    #[test]
    fn test_gradient_box_diagonal() {
        let box_widget = GradientBox::diagonal(Color::GREEN, Color::YELLOW, 15, 10);
        assert_eq!(box_widget.direction, GradientDirection::ToBottomRight);
    }

    #[test]
    fn test_gradient_box_fill_char() {
        let mut box_widget = GradientBox::horizontal(Color::BLUE, Color::RED, 20, 5);
        box_widget = box_widget.fill_char('░');
        assert_eq!(box_widget.fill_char, '░');
    }

    #[test]
    fn half_block_draws_two_gradient_rows_per_cell() {
        use crate::layout::Rect;
        use crate::render::Buffer;

        let g = GradientBox::vertical(Color::BLACK, Color::WHITE, 1, 2).half_block(true);
        let mut buf = Buffer::new(1, 2);
        g.render(&mut RenderContext::new(&mut buf, Rect::new(0, 0, 1, 2)));
        // Four half rows: 0/4, 1/4, 2/4, 3/4 of the way down
        let gradient = Gradient::linear(Color::BLACK, Color::WHITE);
        for y in 0..2u16 {
            let cell = buf.get(0, y).unwrap();
            assert_eq!(cell.symbol, '▀');
            assert_eq!(
                cell.fg,
                Some(gradient.at(f32::from(y * 2) / 4.0)),
                "top of row {y}"
            );
            assert_eq!(
                cell.bg,
                Some(gradient.at(f32::from(y * 2 + 1) / 4.0)),
                "bottom of row {y}"
            );
        }
    }

    #[test]
    fn test_gradient_box_half_block() {
        let box_widget = GradientBox::new(20, 10).half_block(true);
        assert!(box_widget.half_block);
    }

    #[test]
    fn test_gradient_box_animate() {
        let box_widget = GradientBox::new(20, 10).animate(true);
        assert!(box_widget.animated);
    }

    #[test]
    fn test_gradient_box_speed() {
        let box_widget = GradientBox::new(20, 10).speed(2.5);
        assert_eq!(box_widget.speed, 2.5);
    }

    #[test]
    fn test_gradient_box_offset() {
        let box_widget = GradientBox::new(20, 10).offset(0.5);
        assert_eq!(box_widget.offset, 0.5);
    }

    #[test]
    fn test_gradient_box_update_animation() {
        let mut box_widget = GradientBox::new(20, 10).animate(true).speed(1.0);
        let initial_offset = box_widget.offset;
        box_widget.update_animation(Duration::from_secs_f32(0.1));
        assert!(box_widget.offset > initial_offset);
    }

    #[test]
    fn test_gradient_box_reset_animation() {
        let mut box_widget = GradientBox::new(20, 10).offset(0.8);
        box_widget.reset_animation();
        assert_eq!(box_widget.offset, 0.0);
    }

    #[test]
    fn test_gradient_box_animation_disabled() {
        let mut box_widget = GradientBox::new(20, 10).speed(1.0);
        let initial_offset = box_widget.offset;
        box_widget.update_animation(Duration::from_secs_f32(0.1));
        assert_eq!(box_widget.offset, initial_offset); // No change when not animated
    }
}
