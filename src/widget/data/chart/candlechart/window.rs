//! The window of candles shown: panning and zooming it from the keyboard
//! and the mouse wheel (#1258)
//!
//! The window is a horizontal view over the candles, the model
//! [`ScrollState`] keeps for rows: its first candle stays in
//! `0..=candles - shown`, and while it shows the latest candle it follows
//! new ones ([`CandleChart::push`]).

use super::{Candle, CandleChart};
use crate::event::{Key, MouseEvent, MouseEventKind};
use crate::utils::scroll::ScrollState;

impl CandleChart {
    /// Add a candle after the last one. While the window shows the latest
    /// candle it moves on to show the new one, as a log follows its tail.
    pub fn push(&mut self, candle: Candle) {
        let at_end = self.offset.saturating_add(self.width) >= self.data.len();
        self.data.push(candle);
        if at_end {
            self.offset = self.data.len().saturating_sub(self.width);
        }
    }

    /// Move the window over the candles with `scroll`, kept in range;
    /// whether it moved
    fn move_window(&mut self, scroll: impl FnOnce(&mut ScrollState)) -> bool {
        let mut state = ScrollState::new();
        state.set_viewport(self.width.max(1));
        state.set_content(self.data.len());
        state.set_offset(self.offset);
        scroll(&mut state);
        let moved = state.offset() != self.offset;
        self.offset = state.offset();
        moved
    }

    /// Show `by` candles more (or fewer, when negative), at least one and
    /// at most all of them, keeping the latest candle shown where it is;
    /// whether the window changed
    fn zoom(&mut self, by: isize) -> bool {
        let len = self.data.len();
        if len == 0 {
            return false;
        }
        let start = self.offset.min(len.saturating_sub(1));
        let shown = self.width.min(len - start).max(1);
        let end = start + shown;
        let wanted = shown.saturating_add_signed(by).clamp(1, len);
        if wanted == shown {
            return false;
        }
        self.width = wanted;
        self.offset = end.saturating_sub(wanted);
        self.move_window(|_| {});
        true
    }

    /// Pan or zoom the window with a key; whether it changed:
    ///
    /// - Left / Right: one candle earlier or later
    /// - PageUp / PageDown: one window earlier or later
    /// - Home / End: the first candles, the latest candles
    /// - `+` (or `=`) / `-`: one candle fewer or more shown, the latest
    ///   candle shown staying where it is
    pub fn handle_key(&mut self, key: &Key) -> bool {
        match key {
            Key::Left => self.move_window(|s| s.scroll_by(-1)),
            Key::Right => self.move_window(|s| s.scroll_by(1)),
            Key::PageUp => self.move_window(ScrollState::page_up),
            Key::PageDown => self.move_window(ScrollState::page_down),
            Key::Home => self.move_window(ScrollState::scroll_to_top),
            Key::End => self.move_window(ScrollState::scroll_to_end),
            Key::Char('+') | Key::Char('=') => self.zoom(-1),
            Key::Char('-') => self.zoom(1),
            _ => false,
        }
    }

    /// Pan the window with the mouse wheel, one candle a step: up or left
    /// is earlier, down or right is later. The caller checks the event is
    /// over the chart. Whether the window moved.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> bool {
        match event.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollLeft => {
                self.move_window(|s| s.scroll_by(-1))
            }
            MouseEventKind::ScrollDown | MouseEventKind::ScrollRight => {
                self.move_window(|s| s.scroll_by(1))
            }
            _ => false,
        }
    }
}
