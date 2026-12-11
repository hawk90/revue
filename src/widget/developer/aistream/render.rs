//! Drawing the AI stream: visible text, cursor and thinking indicator

use super::{AiStream, StreamCursor, StreamStatus};
use crate::render::{Cell, Modifier};
use crate::style::Color;
use crate::widget::theme::LIGHT_GRAY;
use crate::widget::traits::{RenderContext, View};

impl AiStream {
    /// Get visible text
    fn visible_text(&self) -> String {
        self.content.chars().take(self.visible_chars).collect()
    }

    /// Render thinking indicator
    fn render_thinking(&self, ctx: &mut RenderContext) {
        let indicators = ['⠋', '⠙', '⠹', '⠸'];
        // Reduced motion holds the first glyph
        let frame = if crate::utils::prefers_reduced_motion() {
            0
        } else {
            self.thinking_frame
        };
        let ch = indicators[frame % indicators.len()];

        let mut cell = Cell::new(ch);
        cell.fg = Some(self.cursor_color);
        ctx.set(0, 0, cell);

        let text = " Thinking...";
        for (i, c) in text.chars().enumerate() {
            let mut cell = Cell::new(c);
            cell.fg = Some(LIGHT_GRAY);
            cell.modifier = Modifier::ITALIC;
            ctx.set(1 + i as u16, 0, cell);
        }
    }

    /// Draw the visible text, wrapped at the area's edge when `wrap` is on,
    /// from the scrolled-to row: a stream follows its newest row (#973).
    /// Returns where the cursor goes, the column and row after the last
    /// glyph, on screen: with wrap on, the start of the next row when the
    /// last glyph fills its row, as the next glyph would go (#1102).
    fn render_text(
        &self,
        ctx: &mut RenderContext,
        text_fg: Color,
        text_bg: Option<Color>,
    ) -> (u16, u16) {
        let area = ctx.area;
        let visible = self.visible_text();

        // Lay out in terminal columns: a wide glyph takes two and wraps
        // whole, a zero-width char takes none
        let mut glyphs = Vec::new();
        let (mut x, mut y) = (0u16, 0usize);
        for ch in visible.chars() {
            if ch == '\n' {
                x = 0;
                y += 1;
                continue;
            }
            let w = crate::utils::char_width(ch) as u16;
            if w == 0 {
                continue;
            }
            if self.wrap && x > 0 && x.saturating_add(w) > area.width {
                x = 0;
                y += 1;
            }
            glyphs.push((x, y, ch));
            x = x.saturating_add(w);
        }

        // Where the next glyph goes: past a full row when wrapping, the
        // next row's start
        let past_full_row = self.wrap && x >= area.width;
        if past_full_row {
            x = 0;
            y += 1;
        }

        // The rows in view: that next row counts only while the cursor is
        // drawn on it
        let empty_cursor_row = past_full_row && !self.shows_cursor();
        self.scroll
            .set_content(if empty_cursor_row { y } else { y + 1 });
        self.scroll.set_viewport(area.height as usize);
        let shown = self.scroll.visible();

        let mut glyph = [0u8; 4];
        for &(gx, gy, ch) in &glyphs {
            if !shown.contains(&gy) {
                continue;
            }
            let row = (gy - shown.start) as u16;
            ctx.put_str_with(gx, row, ch.encode_utf8(&mut glyph), area.width, |ch| {
                let mut cell = Cell::new(ch).fg(text_fg);
                cell.bg = text_bg;
                cell
            });
        }
        // Off screen when the cursor's row is scrolled away
        let row = y.checked_sub(shown.start).map_or(area.height, |r| r as u16);
        (x, row)
    }

    /// Whether the stream cursor is drawn: while streaming, unless none
    fn shows_cursor(&self) -> bool {
        self.status == StreamStatus::Streaming && self.cursor != StreamCursor::None
    }

    /// Draw the stream cursor at `(x, y)` while streaming, on even frames
    fn render_cursor(&self, ctx: &mut RenderContext, x: u16, y: u16) {
        if self.shows_cursor() && y < ctx.area.height {
            let cursor_char = match self.cursor {
                StreamCursor::Block => '█',
                StreamCursor::Underline => '_',
                StreamCursor::Bar => '│',
                StreamCursor::None => ' ',
            };

            let mut cell = Cell::new(cursor_char);
            cell.fg = Some(self.cursor_color);
            // Blink effect; reduced motion keeps the cursor shown
            if self.thinking_frame.is_multiple_of(2) || crate::utils::prefers_reduced_motion() {
                ctx.set(x, y, cell);
            }
        }
    }
}

impl View for AiStream {
    crate::impl_view_meta!("AiStream");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width == 0 || area.height == 0 {
            return;
        }

        // The caret color marks where the stream is writing, which a `color`
        // rule cannot say separately from the text - so it stays put and the
        // text is what the stylesheet reaches.
        let text_fg = self.fg.unwrap_or_else(|| ctx.css_color(Color::WHITE));
        let text_bg = self.bg.or_else(|| ctx.css_background_if_set());

        // Show thinking indicator if no content yet
        if self.content.is_empty() && self.show_thinking && self.status == StreamStatus::Streaming {
            self.render_thinking(ctx);
            return;
        }

        let (x, y) = self.render_text(ctx, text_fg, text_bg);
        self.render_cursor(ctx, x, y);
    }
}
