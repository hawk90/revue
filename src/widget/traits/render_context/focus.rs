//! Focus indicator methods for RenderContext

use super::super::event::FocusStyle;
use crate::render::{Cell, Modifier};
use crate::style::Color;

impl RenderContext<'_> {
    /// Draw a focus ring around an area
    pub fn draw_focus_ring(
        &mut self,
        x: u16,
        y: u16,
        w: u16,
        h: u16,
        color: Color,
        style: FocusStyle,
    ) {
        if w < 2 || h < 2 {
            return;
        }

        let (h_char, v_char, tl, tr, bl, br) = match style {
            FocusStyle::Solid => ('─', '│', '┌', '┐', '└', '┘'),
            FocusStyle::Rounded => ('─', '│', '╭', '╮', '╰', '╯'),
            FocusStyle::Double => ('═', '║', '╔', '╗', '╚', '╝'),
            FocusStyle::Dotted => ('╌', '╎', '┌', '┐', '└', '┘'),
            FocusStyle::Bold => ('━', '┃', '┏', '┓', '┗', '┛'),
            FocusStyle::Ascii => ('-', '|', '+', '+', '+', '+'),
        };

        self.draw_char(x, y, tl, color);
        self.draw_char(x + w - 1, y, tr, color);
        self.draw_char(x, y + h - 1, bl, color);
        self.draw_char(x + w - 1, y + h - 1, br, color);
        self.draw_hline(x + 1, y, w - 2, h_char, color);
        self.draw_hline(x + 1, y + h - 1, w - 2, h_char, color);
        self.draw_vline(x, y + 1, h - 2, v_char, color);
        self.draw_vline(x + w - 1, y + 1, h - 2, v_char, color);
    }

    /// Draw a focus ring in the `Rounded` style
    pub fn draw_focus_ring_auto(&mut self, x: u16, y: u16, w: u16, h: u16, color: Color) {
        self.draw_focus_ring(x, y, w, h, color, FocusStyle::Rounded);
    }

    /// Draw a focus underline (for inline elements, relative coordinates)
    pub fn draw_focus_underline(&mut self, x: u16, y: u16, w: u16, color: Color) {
        for i in 0..w {
            let cell = Cell::new('▔').fg(color);
            self.set(x + i, y, cell);
        }
    }

    /// Draw a focus indicator at a specific position
    pub fn draw_focus_marker(&mut self, x: u16, y: u16, color: Color) {
        self.draw_char(x, y, '▶', color);
    }

    /// Draw a focus indicator on the left side of an item
    ///
    /// `y` is relative to the area. The marker is drawn one column before
    /// the area using absolute buffer access. Falls back to column 0 of the
    /// area if it starts at x=0.
    pub fn draw_focus_marker_left(&mut self, y: u16, color: Color) {
        if self.area.x > 0 {
            // Draw outside the area — use absolute buffer access
            let abs_y = self.area.y.saturating_add(y);
            self.buffer
                .set(self.area.x - 1, abs_y, Cell::new('▶').fg(color));
        } else {
            self.draw_char(0, y, '▶', color);
        }
    }

    /// Invert colors in a region (relative coordinates)
    pub fn invert_colors(&mut self, x: u16, y: u16, w: u16, h: u16) {
        for dy in 0..h {
            for dx in 0..w {
                if let Some(cell) = self.get_mut(x + dx, y + dy) {
                    let old_fg = cell.fg;
                    let old_bg = cell.bg;
                    cell.fg = old_bg;
                    cell.bg = old_fg;
                }
            }
        }
    }

    /// Make what the widget has drawn bold if its node has focus: the marker of
    /// a widget with no other part to show focus on. Call it last in `render`.
    pub(crate) fn bold_when_focused(&mut self) {
        if !self.is_focused() {
            return;
        }
        let area = self.area;
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                if self.is_clipped(x, y) {
                    continue;
                }
                if let Some(cell) = self.buffer.get_mut(x, y) {
                    if cell.symbol != ' ' {
                        cell.modifier |= Modifier::BOLD;
                    }
                }
            }
        }
    }

    /// Swap foreground and background in a region to indicate focus, as
    /// [`invert_colors`](Self::invert_colors) does
    pub fn draw_focus_reverse(&mut self, x: u16, y: u16, w: u16, h: u16) {
        self.invert_colors(x, y, w, h);
    }

    /// Apply a focus indicator around the full area, opt-in per widget
    ///
    /// Widgets call this at render start: `ctx.apply_focus_indicator(self.focused, style, color)`
    pub fn apply_focus_indicator(&mut self, focused: bool, style: FocusStyle, color: Color) {
        if focused {
            self.draw_focus_ring(0, 0, self.area.width, self.area.height, color, style);
        }
    }

    /// Apply a default focus indicator (Rounded + Cyan)
    ///
    /// Convenience method for the most common case.
    pub fn apply_default_focus(&mut self, focused: bool) {
        self.apply_focus_indicator(focused, FocusStyle::Rounded, Color::CYAN);
    }

    /// Draw inline bracket focus indicators `[` and `]` at the edges
    /// of a widget region. Renders INSIDE area bounds (no buffer.set).
    ///
    /// # Arguments
    /// * `y` - Row to draw brackets on (relative to area)
    /// * `width` - Widget content width (bracket goes at 0 and width-1)
    /// * `color` - Bracket color (typically Color::CYAN)
    pub fn draw_focus_brackets(&mut self, y: u16, width: u16, color: Color) {
        if width < 2 {
            return;
        }
        let mut left = Cell::new('[');
        left.fg = Some(color);
        self.set(0, y, left);

        let mut right = Cell::new(']');
        right.fg = Some(color);
        self.set(width.saturating_sub(1), y, right);
    }
}

use crate::widget::traits::render_context::RenderContext;
