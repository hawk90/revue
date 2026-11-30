//! Chart axes: tick labels, grid lines and axis titles

use super::render::PlotLayout;
use super::scale::Bounds;
use super::Chart;
use crate::render::Cell;
use crate::style::Color;
use crate::widget::data::chart::chart_common::plot::AxisRange;
use crate::widget::data::chart::chart_common::GridStyle;
use crate::widget::data::chart::chart_render::{
    fit_column, format_axis, put_label, put_text_centered, render_value_x_labels, widest_label,
    x_axis_points, y_axis_ticks,
};
use crate::widget::traits::RenderContext;

impl Chart {
    /// The Y ticks labeled on a plot of `rows` rows, from the top row
    /// down: each tick's row and value, on the nice values of the range
    /// (#1691) and the rows [`AxisRange::cell_from_max`] gives them, the
    /// rows the marks are on (#990), at most one per row (#1615)
    fn y_ticks(&self, y_range: AxisRange, rows: u16) -> Vec<(u16, f64)> {
        y_axis_ticks(rows, self.y_axis.ticks, y_range)
    }

    /// The width of the widest Y tick label drawn on a plot of `rows` rows,
    /// shown in full, in columns: the label column is widened to it, up to
    /// its cap (#1606, #1659)
    pub(super) fn y_label_columns(&self, (_, y_range): Bounds, rows: u16) -> u16 {
        let values: Vec<f64> = self
            .y_ticks(y_range, rows)
            .into_iter()
            .map(|(_, v)| v)
            .collect();
        widest_label(|v, w, l| format_axis(&self.y_axis.format, v, w, l), &values)
    }

    /// Draw Y axis labels, right-aligned in the label column on the rows
    /// of their values' marks, at most one per row (#1615); the axis is formatted together
    /// and a label is never cut: a shorter notation, then a lone `…` (#1659)
    pub(super) fn draw_y_axis(&self, ctx: &mut RenderContext, plot: &PlotLayout, bounds: Bounds) {
        let PlotLayout {
            y_label_width,
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            y_label_x,
            ..
        } = *plot;
        let (_, y_range) = bounds;
        let columns = y_label_width.saturating_sub(1);
        let span = inner_h.saturating_sub(1);
        let style = Cell {
            fg: Some(self.y_axis.color),
            ..Cell::default()
        };
        let ticks = self.y_ticks(y_range, inner_h);
        let values: Vec<f64> = ticks.iter().map(|&(_, v)| v).collect();
        let labels = fit_column(
            |v, w, l| format_axis(&self.y_axis.format, v, w, l),
            &values,
            columns,
        );
        for ((cell, _), label) in ticks.into_iter().zip(labels) {
            let y = inner_y + cell;
            put_label(ctx, &label, (y_label_x, y), columns, true, style);

            // Draw grid line between the ends
            if self.y_axis.grid && cell > 0 && cell < span {
                for x in inner_x..inner_x + inner_w {
                    let ch = self.grid_style.map_or('┄', GridStyle::across);
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(Color::rgb(50, 50, 50));
                    ctx.set(x, y, cell);
                }
            }
        }
    }

    /// Draw X axis labels inside the frame (#990) by the number-fit rule
    /// (#1659): formatted together, centered on their ticks and moved
    /// inside the frame, thinned with both ends kept before they are
    /// rounded, never cut (#1631)
    pub(super) fn draw_x_axis(&self, ctx: &mut RenderContext, plot: &PlotLayout, bounds: Bounds) {
        let PlotLayout {
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            x_label_y,
            inside,
            ..
        } = *plot;
        let (x_range, _) = bounds;
        let span = inner_w.saturating_sub(1);
        let style = Cell {
            fg: Some(self.x_axis.color),
            ..Cell::default()
        };
        let frame = (inside.x, inside.x.saturating_add(inside.width));
        render_value_x_labels(
            ctx,
            (inner_x, span),
            (x_range, self.x_axis.ticks, &self.x_axis.format),
            (x_label_y, frame),
            (style, None),
        );

        // Grid lines between the ends on every tick of the step, at most
        // one per column, as ScatterChart draws them: the labels of any
        // gap are on multiples of that step, so each sits on a line (#1707)
        if self.x_axis.grid {
            let columns = x_axis_points(x_range, self.x_axis.ticks, (0, span), 1);
            for (column, _) in columns.into_iter().filter(|&(c, _)| c > 0 && c < span) {
                for y in inner_y..inner_y + inner_h {
                    let ch = self.grid_style.map_or('┊', GridStyle::upright);
                    let mut cell = Cell::new(ch);
                    cell.fg = Some(Color::rgb(50, 50, 50));
                    ctx.set(inner_x + column, y, cell);
                }
            }
        }
    }

    /// Draw axis titles, inside the frame (the border, when there is one)
    pub(super) fn draw_axis_titles(&self, ctx: &mut RenderContext, plot: &PlotLayout) {
        let PlotLayout {
            inner_x,
            inner_y,
            inner_w,
            inner_h,
            x_label_y,
            y_title_x,
            inside,
            ..
        } = *plot;
        let right = inside.x.saturating_add(inside.width);
        let bottom = inside.y.saturating_add(inside.height);
        if let (Some(title), Some(x)) = (self.y_axis.title.as_deref(), y_title_x) {
            // Draw vertically in its own column left of the labels (#1708),
            // one char per row, so char count governs height
            let char_count = u16::try_from(title.chars().count()).unwrap_or(u16::MAX);
            let y_start = inner_y + (inner_h.saturating_sub(char_count)) / 2;
            // A title longer than the rows down to the frame's bottom is
            // cut with `…` on its last row (#1692)
            let rows = usize::from(bottom.saturating_sub(y_start));
            let cut = title.chars().count() > rows;
            let shown = title
                .chars()
                .take(if cut { rows.saturating_sub(1) } else { rows })
                .chain(cut.then_some('…').filter(|_| rows > 0));
            for (y, ch) in (y_start..bottom).zip(shown) {
                let mut cell = Cell::new(ch);
                cell.fg = Some(self.y_axis.color);
                ctx.set(x, y, cell);
            }
        }

        if let Some(ref title) = self.x_axis.title {
            // Centered under the plot, cut with `…` at the frame (#1681)
            let y = x_label_y + 1;
            if y < bottom {
                let width = inner_w.min(right.saturating_sub(inner_x));
                put_text_centered(ctx, title, (inner_x, width), y, self.x_axis.color);
            }
        }
    }
}
