//! LogViewer rendering: the `View` impl

use super::LogViewer;
use crate::render::{Cell, Modifier};
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::number_fit::fit_first;
use crate::utils::unicode::{display_width, display_width_u16, truncate_with_ellipsis};
use crate::widget::data::log_viewer::entry::LogEntry;
use crate::widget::theme::{DARK_GRAY, DISABLED_FG};
use crate::widget::traits::{RenderContext, View};

/// Column widths of one row: the optional prefix columns, then the message
struct Columns {
    line_number: u16,
    bookmark: u16,
    timestamp: u16,
    level: u16,
    source: u16,
    message: u16,
}

impl Columns {
    fn new(viewer: &LogViewer, width: u16) -> Self {
        // The numbers are right-aligned in at least five columns, wider when
        // a number has more digits, and a space after them
        let line_number = if viewer.show_line_numbers {
            let widest = viewer
                .entries
                .iter()
                .map(|entry| entry.line_number)
                .max()
                .unwrap_or(0);
            let digits = widest.checked_ilog10().map_or(1, |log| log + 1);
            (digits.max(5) + 1) as u16
        } else {
            0
        };
        let bookmark = 2;
        // As wide as the widest timestamp and a space, at least 12 columns,
        // but never past the area (#1667)
        let timestamp = if viewer.show_timestamps {
            let widest = viewer
                .entries
                .iter()
                .filter_map(|entry| entry.timestamp.as_deref())
                .map(display_width)
                .max()
                .unwrap_or(0);
            let room = width.saturating_sub(line_number + bookmark);
            u16::try_from(widest + 1)
                .unwrap_or(u16::MAX)
                .max(12)
                .min(room)
        } else {
            0
        };
        // The icon, the 3-letter label and a space, but never past the
        // area: in less room the label is dropped whole and the icon keeps
        // its space where it fits (#1730)
        let level = if viewer.show_levels {
            let room = width.saturating_sub(line_number + bookmark + timestamp);
            if room >= 5 {
                5
            } else {
                room.min(2)
            }
        } else {
            0
        };
        // 12 columns with the space after it, but never past the area,
        // like the timestamp (#1723)
        let source = if viewer.show_source {
            let room = width.saturating_sub(line_number + bookmark + timestamp + level);
            12.min(room)
        } else {
            0
        };
        let prefix = line_number + bookmark + timestamp + level + source;
        Self {
            line_number,
            bookmark,
            timestamp,
            level,
            source,
            message: width.saturating_sub(prefix),
        }
    }

    fn bookmark_x(&self) -> u16 {
        self.line_number
    }

    fn timestamp_x(&self) -> u16 {
        self.bookmark_x() + self.bookmark
    }

    fn level_x(&self) -> u16 {
        self.timestamp_x() + self.timestamp
    }

    fn source_x(&self) -> u16 {
        self.level_x() + self.level
    }

    fn message_x(&self) -> u16 {
        self.source_x() + self.source
    }
}

/// A timestamp in `width` columns, by the time ladder of the number-fit rule
/// (#1659), as `fit_time`: in full, then its seconds dropped, then its date
/// dropped (`HH:MM`), then a lone `…`. A time is never cut; text
/// that holds no `HH:MM` time is cut with `…` like other text.
fn fit_timestamp(ts: &str, width: usize) -> String {
    let full = ts.to_string();
    if display_width(ts) <= width {
        return full;
    }
    // The time: the first `HH:MM` at the start or after a date separator
    let is_hm = |s: &str| {
        let b = s.as_bytes();
        b.len() >= 5
            && b[..2].iter().all(u8::is_ascii_digit)
            && b[2] == b':'
            && b[3..5].iter().all(u8::is_ascii_digit)
    };
    let start = if is_hm(ts) {
        Some(0)
    } else {
        ts.char_indices()
            .find(|&(i, c)| matches!(c, 'T' | ' ') && is_hm(&ts[i + 1..]))
            .map(|(i, _)| i + 1)
    };
    let Some(start) = start else {
        return truncate_with_ellipsis(ts, width);
    };
    let time = &ts[start..];
    let hm = &time[..5];
    let b = time.as_bytes();
    let hms = (b.len() >= 8 && b[5] == b':' && b[6..8].iter().all(u8::is_ascii_digit))
        .then(|| &time[..8]);
    let date = &ts[..start];
    let mut forms = Vec::new();
    if !date.is_empty() {
        if let Some(hms) = hms {
            forms.push(format!("{date}{hms}"));
        }
        forms.push(format!("{date}{hm}"));
    } else if let Some(hms) = hms {
        forms.push(hms.to_string());
    }
    forms.push(hm.to_string());
    fit_first(forms, width)
}

/// One entry being drawn: its row, its index in `entries`, and its colors
struct Row<'a> {
    y: u16,
    entry_idx: usize,
    entry: &'a LogEntry,
    is_selected: bool,
    bg: Option<Color>,
}

/// A cell with `fg` and `bg`
fn cell(ch: char, fg: Color, bg: Option<Color>) -> Cell {
    let mut cell = Cell::new(ch);
    cell.fg = Some(fg);
    cell.bg = bg;
    cell
}

impl View for LogViewer {
    crate::impl_view_meta!("LogViewer");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let filtered: Vec<_> = self.filtered_entries().collect();

        if filtered.is_empty() {
            self.render_empty(ctx);
            return;
        }

        let columns = Columns::new(self, area.width);

        // Visible range: one row per entry
        let visible_height = area.height as usize;
        self.scroll.set_content(filtered.len());
        self.scroll.set_viewport(visible_height);
        let visible = self.scroll.visible();
        let (start, end) = (visible.start, visible.end);

        for (view_idx, (entry_idx, entry)) in
            filtered.iter().enumerate().skip(start).take(end - start)
        {
            let y = (view_idx - start) as u16;
            if y >= area.height {
                break;
            }
            let is_selected = self.selection.is_selected(view_idx);
            let row = Row {
                y,
                entry_idx: *entry_idx,
                entry,
                is_selected,
                bg: if is_selected {
                    Some(self.selected_bg)
                } else {
                    self.bg
                },
            };
            self.render_row(ctx, &row, &columns);
        }

        if filtered.len() > visible_height && area.width > 0 && area.height > 0 {
            self.draw_scroll_indicator(ctx, filtered.len());
        }

        if self.scroll.is_following() {
            self.draw_tail_indicator(ctx);
        }
    }
}

impl LogViewer {
    /// "No log entries", centered
    fn render_empty(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        let msg = "No log entries";
        let x = (area.width.saturating_sub(display_width_u16(msg))) / 2;
        let y = area.height / 2;
        let mut dx: u16 = 0;
        for ch in msg.chars() {
            let cw = char_width(ch) as u16;
            ctx.set(x + dx, y, cell(ch, DISABLED_FG, self.bg));
            dx += cw;
        }
    }

    /// One entry on row `y`: the background, the prefix columns, the message
    fn render_row(&self, ctx: &mut RenderContext, row: &Row, columns: &Columns) {
        let (y, entry, row_bg) = (row.y, row.entry, row.bg);

        for x in 0..ctx.area.width {
            let mut blank = Cell::new(' ');
            blank.bg = row_bg;
            ctx.set(x, y, blank);
        }

        if self.show_line_numbers {
            let digits = columns.line_number as usize - 1;
            let num_str = format!("{:>digits$}", entry.line_number);
            for (x, ch) in (0..).zip(num_str.chars()) {
                ctx.set(x, y, cell(ch, self.line_number_fg, row_bg));
            }
        }

        let bookmark_char = if entry.bookmarked { '★' } else { ' ' };
        let x = columns.bookmark_x();
        ctx.set(x, y, cell(bookmark_char, self.bookmark_fg, row_bg));
        let mut x = columns.timestamp_x();

        if self.show_timestamps {
            if let Some(ref ts) = entry.timestamp {
                let ts_display = fit_timestamp(ts, columns.timestamp.saturating_sub(1).into());
                self.draw_chars(ctx, x, y, &ts_display, self.timestamp_fg, row_bg);
            }
            x = columns.level_x();
        }

        if self.show_levels {
            let level_color = entry.level.color();
            if columns.level > 0 {
                ctx.set(x, y, cell(entry.level.icon(), level_color, row_bg));
            }
            x += 1;
            let label = if columns.level >= 5 {
                entry.level.label()
            } else {
                ""
            };
            for ch in label.chars().take(3) {
                let mut label = cell(ch, level_color, row_bg);
                label.modifier |= Modifier::BOLD;
                ctx.set(x, y, label);
                x += 1;
            }
            x = columns.source_x();
        }

        if self.show_source {
            if let Some(ref src) = entry.source {
                let src_display =
                    truncate_with_ellipsis(src, columns.source.saturating_sub(1).into());
                self.draw_chars(ctx, x, y, &src_display, self.source_fg, row_bg);
            }
            x = columns.message_x();
        }

        self.draw_message(ctx, x, row, columns.message);
    }

    /// `text` from `x`, one cell per character, advancing by its width
    fn draw_chars(
        &self,
        ctx: &mut RenderContext,
        x: u16,
        y: u16,
        text: &str,
        fg: Color,
        bg: Option<Color>,
    ) {
        let mut x = x;
        for ch in text.chars() {
            ctx.set(x, y, cell(ch, fg, bg));
            x += char_width(ch) as u16;
        }
    }

    /// The message from `x`, cut at `width`, with the search matches
    /// highlighted
    fn draw_message(&self, ctx: &mut RenderContext, x: u16, row: &Row, width: u16) {
        let (y, entry, is_selected, row_bg) = (row.y, row.entry, row.is_selected, row.bg);
        let level_color = entry.level.color();
        let matches_for_entry: Vec<_> = self
            .search_matches
            .iter()
            .filter(|m| m.entry_index == row.entry_idx)
            .collect();

        // Search match indices are byte offsets from the find() call in update_search
        let mut col_dx: u16 = 0;
        let mut byte_pos: usize = 0;
        for ch in entry.message.chars() {
            let cw = char_width(ch) as u16;
            if col_dx + cw > width {
                break;
            }
            let in_match = matches_for_entry
                .iter()
                .any(|m| byte_pos >= m.start && byte_pos < m.end);

            let mut cell = Cell::new(ch);
            cell.fg = Some(if is_selected {
                Color::WHITE
            } else {
                level_color
            });
            cell.bg = if in_match {
                Some(self.search_highlight_bg)
            } else {
                row_bg
            };
            if in_match {
                cell.fg = Some(Color::BLACK);
                cell.modifier |= Modifier::BOLD;
            }
            if is_selected {
                cell.modifier |= Modifier::BOLD;
            }
            ctx.set(x + col_dx, y, cell);
            col_dx += cw;
            byte_pos += ch.len_utf8();
        }
    }

    /// The one-cell scroll position marker in the last column
    fn draw_scroll_indicator(&self, ctx: &mut RenderContext, total: usize) {
        let area = ctx.area;
        let visible_height = area.height as usize;
        let scroll_ratio = self.scroll.offset() as f32 / (total - visible_height) as f32;
        let indicator_pos = (scroll_ratio * (area.height as f32 - 1.0)) as u16;
        let indicator_y = indicator_pos.min(area.height - 1);

        let mut marker = Cell::new('█');
        marker.fg = Some(DARK_GRAY);
        ctx.set(area.width - 1, indicator_y, marker);
    }

    /// "◉ TAIL" at the top right
    fn draw_tail_indicator(&self, ctx: &mut RenderContext) {
        let indicator = "◉ TAIL";
        let indicator_w = display_width_u16(indicator);
        let x = ctx.area.width.saturating_sub(indicator_w.saturating_add(2));
        let mut dx: u16 = 0;
        for ch in indicator.chars() {
            let cw = char_width(ch) as u16;
            ctx.set(x + dx, 0, cell(ch, Color::GREEN, self.bg));
            dx += cw;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Rect;
    use crate::render::Buffer;

    #[test]
    fn test_render_in_zero_sized_area() {
        let mut viewer = LogViewer::new();
        viewer.push("first");
        viewer.push("second");
        for (w, h) in [(40, 0), (0, 1), (0, 0)] {
            let mut buffer = Buffer::new(40, 5);
            let mut ctx = RenderContext::new(&mut buffer, Rect::new(0, 0, w, h));
            viewer.render(&mut ctx);
        }
    }
}
