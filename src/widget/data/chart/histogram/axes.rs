//! Histogram axis labels: bin values and counts, for both orientations

use super::Histogram;
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::widget::data::chart::chart_common::plot::label_ticks;
use crate::widget::data::chart::chart_common::AxisFormat;
use crate::widget::data::chart::chart_render::{
    put_label, render_grid_lines, render_x_tick_labels,
};
use crate::widget::traits::RenderContext;

impl Histogram {
    /// The decimals of a count axis label: none for counts; for density
    /// and cumulative histograms two, unless the maximum is under 0.01,
    /// which two decimals show as `0.00`: then as many as two significant
    /// digits of it take, so the maximum keeps its label (#1630)
    fn count_decimals(&self) -> usize {
        if !(self.density || self.cumulative) {
            return 0;
        }
        let max = self.max_value();
        if max >= 0.01 {
            return 2;
        }
        // f64 has about 17 significant digits
        (1.0 - max.log10().floor()).clamp(2.0, 17.0) as usize
    }

    /// The decimals the count axis's labels show: an explicit Y axis
    /// format's, or [`count_decimals`](Self::count_decimals) for
    /// [`AxisFormat::Auto`]; `None` for a custom format, whose labels are
    /// opaque
    fn shown_decimals(&self) -> Option<usize> {
        match self.y_axis.format {
            AxisFormat::Auto => Some(self.count_decimals()),
            AxisFormat::Integer => Some(0),
            AxisFormat::Fixed(n) => Some(n),
            // Whole percents of the value
            AxisFormat::Percent => Some(2),
            AxisFormat::Custom(_) => None,
        }
    }

    /// The count axis label of `value`: in the Y axis's format when one is
    /// set, else a whole count or the decimals of
    /// [`count_decimals`](Self::count_decimals)
    fn count_label(&self, value: f64) -> String {
        match self.y_axis.format {
            AxisFormat::Auto => format!("{:.1$}", value, self.count_decimals()),
            _ => self.y_axis.format_value(value),
        }
    }

    /// `value` as its count axis label shows it, rounded to the decimals
    /// of [`shown_decimals`](Self::shown_decimals)
    fn shown_count(&self, value: f64) -> f64 {
        let Some(decimals) = self.shown_decimals() else {
            return value;
        };
        // f64 has about 17 significant digits
        let scale = 10f64.powi(decimals.min(17) as i32);
        (value * scale).round() / scale
    }

    /// The count axis values labeled along `cells` cells, from the maximum
    /// down to 0, with their labels: tick `i` of the Y axis's ticks at the
    /// maximum times `1 - i / ticks`, taken at the value its label shows,
    /// and a tick whose label is the one before it again skipped. The
    /// labels fall with the ticks, so none repeats; the maximum count is
    /// whole and so is 0, so both ends are kept (#1624, #990). Past four
    /// ticks per cell only four per cell are looked at, so a huge tick
    /// count costs no more than the cells (#1616).
    fn count_ticks(&self, cells: u16) -> Vec<(f64, String)> {
        let y_max = self.max_value();
        let ticks = self.y_axis.ticks.max(1);
        let mut kept: Vec<(f64, String)> = Vec::new();
        for (i, _) in label_ticks(ticks, cells.saturating_mul(4).max(1), 1) {
            let value = self.shown_count(y_max * (1.0 - i as f64 / ticks as f64));
            let label = self.count_label(value);
            if kept.last().is_some_and(|(_, last)| *last == label) {
                continue;
            }
            kept.push((value, label));
        }
        kept
    }

    /// The labels left of a plot `rows` rows tall, from the top row down:
    /// counts from the maximum down to 0 for a vertical histogram (each
    /// once), the X axis's bin value ticks from the lowest up for a
    /// horizontal one (no labels without bins)
    pub(super) fn left_labels(&self, horizontal: bool, rows: u16) -> Vec<String> {
        let Some(range) = self.bin_range() else {
            return Vec::new();
        };
        if horizontal {
            range
                .ticks(&self.x_axis, rows.saturating_sub(1), 1, false)
                .into_iter()
                .map(|tick| tick.label)
                .collect()
        } else {
            self.count_ticks(rows)
                .into_iter()
                .map(|(_, label)| label)
                .collect()
        }
    }

    /// The count labels of a vertical histogram with their rows: each on
    /// the top row of a bar of its count and 0 on the bottom row; a label
    /// on the row of the one above it is skipped, except 0, which takes
    /// that row (#1624)
    fn count_label_rows(&self, chart_area: Rect) -> Vec<(u16, String)> {
        let rows = chart_area.height;
        let mut labels: Vec<(u16, String)> = Vec::new();
        let ticks = self.count_ticks(rows);
        let last = ticks.len().saturating_sub(1);
        for (n, (value, label)) in ticks.into_iter().enumerate() {
            let y = chart_area.y + rows - self.bar_cells(value, rows).max(1);
            if labels.last().is_some_and(|&(above, _)| above == y) {
                if n < last {
                    continue;
                }
                labels.pop();
            }
            labels.push((y, label));
        }
        labels
    }

    /// Draw the grid `grid` turns on, under the bars: its lines on the
    /// cells of the labels, the count labels' rows (or columns, for a
    /// horizontal histogram) and the bin value ticks
    pub(super) fn render_grid(&self, ctx: &mut RenderContext, chart_area: Rect, horizontal: bool) {
        let Some(range) = self.bin_range() else {
            return;
        };
        let (along, across) = if horizontal {
            (chart_area.height, chart_area.width)
        } else {
            (chart_area.width, chart_area.height)
        };
        let gap = if horizontal { 1 } else { 2 };
        let bins: Vec<u16> = range
            .ticks(&self.x_axis, along.saturating_sub(1), gap, false)
            .iter()
            .map(|tick| tick.cell)
            .collect();
        let counts: Vec<u16> = if horizontal {
            let mut columns: Vec<u16> = self
                .count_ticks(across)
                .iter()
                .map(|&(value, _)| self.bar_cells(value, across).max(1) - 1)
                .collect();
            columns.dedup();
            columns
        } else {
            self.count_label_rows(chart_area)
                .iter()
                .map(|&(y, _)| y - chart_area.y)
                .collect()
        };
        let (columns, rows) = if horizontal {
            (counts, bins)
        } else {
            (bins, counts)
        };
        render_grid_lines(ctx, chart_area, &self.grid, &columns, &rows);
    }

    /// Render axis labels for a horizontal histogram: bin values down the
    /// left side, counts along the bottom
    pub(super) fn render_axes_horizontal(
        &self,
        ctx: &mut RenderContext,
        area: Rect,
        chart_area: Rect,
    ) {
        let Some(range) = self.bin_range() else {
            return;
        };

        // Bin value labels down the left side, lowest at the top, on the
        // rows of the bars (#1627), in the label column before the chart's
        // gap column; a wider label is cut with `…`
        let columns = chart_area.x.saturating_sub(area.x + 1);
        let span = chart_area.height.saturating_sub(1);
        let style = Cell {
            fg: Some(self.x_axis.color),
            ..Cell::default()
        };
        for tick in range.ticks(&self.x_axis, span, 1, false) {
            let y = chart_area.y + tick.cell;
            put_label(ctx, &tick.label, (area.x, y), columns, false, style);
        }

        let mut put_str = |text: &str, x: u16, y: u16, max_x: u16, fg: Color| {
            let mut dx: u16 = 0;
            for ch in text.chars() {
                let cx = x.saturating_add(dx);
                if cx >= max_x {
                    break;
                }
                if y < area.y + area.height {
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(fg);
                    ctx.set(cx, y, cell);
                }
                dx = dx.saturating_add(char_width(ch) as u16);
            }
        };

        // Count labels along the bottom, from 0 on the left to the maximum on
        // the right, each once, centered on the last cell of a bar of that
        // count (#1624); a label that would touch the previous one is
        // skipped
        let y = area.y + area.height - 1;
        let right_edge = chart_area.x + chart_area.width;
        let mut next_free = chart_area.x;
        for (value, label) in self.count_ticks(chart_area.width).into_iter().rev() {
            let width = crate::utils::unicode::display_width_u16(&label);
            let tick = chart_area.x + self.bar_cells(value, chart_area.width).max(1) - 1;
            let start = tick
                .saturating_sub(width / 2)
                .max(chart_area.x)
                .min(right_edge.saturating_sub(width));
            if start < next_free {
                continue;
            }
            put_str(&label, start, y, right_edge, self.y_axis.color);
            next_free = start.saturating_add(width).saturating_add(1);
        }
    }

    /// Render axis labels: counts left of `chart_area`, bin values under it
    pub(super) fn render_axes(&self, ctx: &mut RenderContext, area: Rect, chart_area: Rect) {
        let Some(range) = self.bin_range() else {
            return;
        };

        // Count labels, left-aligned in the label column before the
        // chart's gap column, each on the top row of a bar of its count
        // and 0 on the bottom row; a label on the row of the one above it
        // is skipped, except 0, which takes that row (#1624). A wider
        // label is cut with `…`.
        let y_label_width = chart_area.x.saturating_sub(area.x);
        let columns = y_label_width.saturating_sub(1);
        let style = Cell {
            fg: Some(self.y_axis.color),
            ..Cell::default()
        };
        let labels = self.count_label_rows(chart_area);
        for (y, label) in labels {
            put_label(ctx, &label, (area.x, y), columns, false, style);
        }

        // Bin value labels under the chart: the first bin's start on its
        // first column and the last bin's end on its last, on the columns
        // of the bars (#1627), centered on their ticks and cut with `…` to
        // the columns between labeled ticks less one (#1623)
        let span = chart_area.width.saturating_sub(1);
        let ticks = range.ticks(&self.x_axis, span, 2, false);
        let style = Cell {
            fg: Some(self.x_axis.color),
            ..Cell::default()
        };
        let right = area.x.saturating_add(area.width);
        render_x_tick_labels(
            ctx,
            (chart_area.x, span),
            &ticks,
            (area.y + area.height - 1, (area.x, right)),
            style,
            None,
        );
    }
}
