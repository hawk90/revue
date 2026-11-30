//! Vertical bars: value above (all values formatted together, each in the
//! free cells of its row around its bar, never cut, #1659 and #1693), bar
//! rising from the label row, name below (spread over the free cells of
//! the label row, cut with `…` only when it still does not fit, #1699);
//! `…` after the last bar when bars are left out

use super::BarChart;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::number_fit::format_set_slots;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_render::{
    fit_items, place_in_room, spread_names, spread_room, RowSpan,
};
use crate::widget::traits::RenderContext;

impl BarChart {
    /// Render vertical bars
    pub(super) fn render_vertical(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width == 0 || area.height == 0 || self.bars.is_empty() {
            return;
        }

        let max_value = self.calculate_max();

        // Reserve space for labels and values
        let label_height = 1;
        let value_height = if self.show_values { 1 } else { 0 };
        let bar_area_height = area.height.saturating_sub(label_height + value_height);

        // Bars that do not fit are left out, and `…` on the label row
        // takes the first cell of the first one's slot
        let total_bar_width = self.bar_width.saturating_add(self.gap);
        let (shown, marker) =
            fit_items(self.bars.len(), total_bar_width, self.bar_width, area.width);
        let mut x = 0u16;

        let heights: Vec<u16> = self
            .bars
            .iter()
            .take(shown)
            .map(|bar| self.bar_height(bar.value, max_value, bar_area_height))
            .collect();
        let value_labels = if self.show_values && shown > 0 && bar_area_height > 0 {
            self.value_labels(&heights, bar_area_height, area.width)
        } else {
            Vec::new()
        };
        let names = self.name_labels(shown, marker, area.width);

        for (n, bar) in self.bars.iter().take(shown).enumerate() {
            let bar_height = heights[n];

            // A bar's own color wins; otherwise the stylesheet, then the chart's.
            let color = bar
                .color
                .or(self.fg)
                .unwrap_or_else(|| ctx.css_color(Color::CYAN));

            // Draw bar (from bottom up), below the reserved value row
            for row in 0..bar_height {
                let y = value_height + bar_area_height - 1 - row;
                for col in 0..self.bar_width.min(area.width.saturating_sub(x)) {
                    if x + col < area.width {
                        let mut cell = Cell::new('█');
                        cell.fg = Some(color);
                        ctx.set(x + col, y, cell);
                    }
                }
            }

            // Draw value above bar
            if let Some(Some((value_x, value_y, value_str))) = value_labels.get(n) {
                let mut dx: u16 = 0;
                for ch in value_str.chars() {
                    if value_x + dx < area.width {
                        ctx.set(value_x + dx, *value_y, Cell::new(ch));
                    }
                    dx += char_width(ch) as u16;
                }
            }

            // Draw label below: a name spread over the free cells of the
            // label row, cut with `…` only when it still does not fit (#1699)
            if let Some(Some((label_x, label))) = names.get(n) {
                let mut dx: u16 = 0;
                for ch in label.chars() {
                    if label_x + dx < area.width {
                        ctx.set(label_x + dx, area.height - 1, Cell::new(ch));
                    }
                    dx += char_width(ch) as u16;
                }
            }

            x = x.saturating_add(total_bar_width);
        }

        if let Some(marker_x) = marker {
            ctx.set(marker_x, area.height - 1, Cell::new('…'));
        }
    }
}

impl BarChart {
    /// The rows a bar of `value` takes in `rows` rows (by its absolute
    /// value, as horizontal bars do; a `max` below the data still draws
    /// inside the chart)
    fn bar_height(&self, value: f64, max_value: f64, rows: u16) -> u16 {
        if max_value > 0.0 {
            ((value.abs() / max_value) * rows as f64).min(f64::from(rows)) as u16
        } else {
            0
        }
    }

    /// Each shown bar's name on the label row: its column and its text
    ///
    /// A name is centered on its bar and owns the bar's columns and its gap
    /// but one; it spreads over the free cells of the row by
    /// `spread_names` (#1699). With bars left out, the names stop one
    /// column before the `…` (at it when there is no gap).
    fn name_labels(
        &self,
        shown: usize,
        marker: Option<u16>,
        width: u16,
    ) -> Vec<Option<(u16, String)>> {
        let step = self.bar_width.saturating_add(self.gap);
        let x_of = |n: usize| (n as u16).saturating_mul(step);
        let end = match (marker, shown.checked_sub(1)) {
            (Some(m), Some(last)) => m
                .saturating_sub(1)
                .max(x_of(last).saturating_add(self.bar_width))
                .min(m),
            _ => width,
        };
        let names: Vec<&str> = self
            .bars
            .iter()
            .take(shown)
            .map(|b| b.label.as_str())
            .collect();
        let owns: Vec<(u16, u16)> = (0..shown)
            .map(|n| {
                let own_end = x_of(n)
                    .saturating_add(self.bar_width)
                    .saturating_add(self.gap.saturating_sub(1));
                (x_of(n).min(end), own_end.min(end))
            })
            .collect();
        let center =
            |n: usize, w: u16| i32::from(x_of(n)) + (i32::from(self.bar_width) - i32::from(w)) / 2;
        spread_names(&names, &owns, center, (0, end))
    }

    /// Each shown bar's value label: its column, its row and its text
    ///
    /// A value sits on the row above its bar, centered on the bar. It may
    /// spread over the free cells of that row (#1693): over a neighbor's
    /// columns when that neighbor's bar does not reach the row, and halfway
    /// into the free columns toward a neighbor whose value is on the same
    /// row, keeping one free column between the two numbers. A value never
    /// takes less than its bar's columns and its gap but one. The values
    /// are formatted together, each in its own room, by the number-fit rule
    /// (#1659): spreading is the widening step, before short notation. A
    /// value with no row above its bar is `None`.
    fn value_labels(
        &self,
        heights: &[u16],
        bar_area_height: u16,
        width: u16,
    ) -> Vec<Option<(u16, u16, String)>> {
        let step = self.bar_width.saturating_add(self.gap);
        let x_of = |n: usize| (n as u16).saturating_mul(step);
        // The first row of the bar area is row 1, below the value row
        let top = |n: usize| (heights[n] > 0).then(|| 1 + bar_area_height - heights[n]);
        let row = |n: usize| {
            let value_y = bar_area_height - heights[n].saturating_sub(1).min(bar_area_height);
            value_y.checked_sub(1)
        };
        // The columns value `n` may take: from its left bound to its right
        let room = |n: usize| -> Option<(u16, u16)> {
            let r = row(n)?;
            let own_end = x_of(n)
                .saturating_add(self.bar_width)
                .saturating_add(self.gap.saturating_sub(1));
            let others = (0..heights.len()).filter(|&j| j != n).map(|j| {
                if top(j).is_some_and(|t| t <= r) {
                    // A bar on this row: up to its columns
                    RowSpan::Block(x_of(j), x_of(j).saturating_add(self.bar_width))
                } else if row(j) == Some(r) {
                    // A value on this row: each takes half of the free
                    // columns between their own slots, with one between
                    let end = x_of(j)
                        .saturating_add(self.bar_width)
                        .saturating_add(self.gap.saturating_sub(1));
                    RowSpan::Label(x_of(j), end)
                } else {
                    RowSpan::Free
                }
            });
            spread_room((x_of(n), own_end), others, (0, width))
        };
        let rooms: Vec<Option<(u16, u16)>> = (0..heights.len()).map(room).collect();
        let values: Vec<f64> = self
            .bars
            .iter()
            .take(heights.len())
            .map(|b| b.value)
            .collect();
        let widths: Vec<usize> = rooms
            .iter()
            .map(|room| room.map_or(usize::MAX, |(l, r)| usize::from(r - l)))
            .collect();
        let labels = format_set_slots(&values, &widths, None);
        labels
            .into_iter()
            .enumerate()
            .map(|(n, label)| {
                let (left, right) = rooms[n]?;
                let r = row(n)?;
                let w = display_width_u16(&label);
                // Centered on the bar, then moved into its room
                let centered = i32::from(x_of(n)) + (i32::from(self.bar_width) - i32::from(w)) / 2;
                let x = place_in_room(centered, w, (left, right));
                Some((x, r, label))
            })
            .collect()
    }
}
