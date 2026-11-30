//! Chart axes: grid lines, tick labels and axis titles

use super::labels::{
    draw_x_labels, fit_column, fit_x_labels, format_axis, put_label, under_cover, widest_label,
};
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::unicode::{display_width_u16, truncate_with_ellipsis};
use crate::widget::data::chart::chart_common::plot::{label_ticks, AxisRange};
use crate::widget::data::chart::chart_common::{Axis, AxisFormat, ChartGrid};
use crate::widget::traits::RenderContext;

// ============================================================================
// Grid Rendering
// ============================================================================

/// Render grid lines in the chart area, at most one per row or column
/// however many ticks there are: tick `i` of `ticks` on the column and
/// row its tick label and the marks use, the first on the left and
/// top edges and the last on the right and bottom ones (#1622)
///
/// The `chart_area` parameter uses **relative** coordinates.
pub fn render_grid(
    ctx: &mut RenderContext,
    chart_area: Rect,
    grid: &ChartGrid,
    x_ticks: usize,
    y_ticks: usize,
) {
    if chart_area.width == 0 || chart_area.height == 0 {
        return;
    }
    let cells = |ticks: usize, cells: u16| -> Vec<u16> {
        label_ticks(ticks, cells - 1, 1)
            .into_iter()
            .map(|(_, offset)| offset)
            .collect()
    };
    let columns = cells(x_ticks, chart_area.width);
    let rows = cells(y_ticks, chart_area.height);
    render_grid_lines(ctx, chart_area, grid, &columns, &rows);
}

/// Draw `grid`'s lines across `chart_area`: a vertical line on each of
/// `columns` and a horizontal one on each of `rows` (offsets from the
/// area's left column and top row) that `grid` turns on; offsets past the
/// area are skipped. For a chart whose ticks are not evenly spaced, so
/// the lines sit on its labels. The lines are drawn in `grid`'s
/// [`GridStyle`](crate::widget::data::chart::GridStyle) (#1720); each
/// line still meets the left or bottom edge in `├` or `┴`, its tick mark.
pub(crate) fn render_grid_lines(
    ctx: &mut RenderContext,
    chart_area: Rect,
    grid: &ChartGrid,
    columns: &[u16],
    rows: &[u16],
) {
    if chart_area.width == 0 || chart_area.height == 0 {
        return;
    }
    let grid_color = grid.effective_color();
    let (across, upright) = (grid.char(), grid.vertical_char());
    let bottom = chart_area.y + chart_area.height - 1;

    if grid.x {
        // Vertical grid lines
        for &offset in columns.iter().filter(|&&c| c < chart_area.width) {
            let x = chart_area.x + offset;
            for y in chart_area.y..=bottom {
                let ch = if y == bottom { '┴' } else { upright };
                let mut cell = Cell::new(ch);
                cell.fg = Some(grid_color);
                ctx.set(x, y, cell);
            }
        }
    }

    if grid.y {
        // Horizontal grid lines
        for &offset in rows.iter().filter(|&&r| r < chart_area.height) {
            let y = chart_area.y + offset;
            for x in chart_area.x..chart_area.x + chart_area.width {
                let ch = if x == chart_area.x { '├' } else { across };
                let mut cell = Cell::new(ch);
                cell.fg = Some(grid_color);
                ctx.set(x, y, cell);
            }
        }
    }
}

// ============================================================================
// Axis Rendering
// ============================================================================

/// The ticks of `axis` labeled on a plot of `rows` rows, from the top
/// row down: each tick's row and value, on the nice values of the range
/// ([`AxisRange::tick_points`], #1691) and the rows
/// [`AxisRange::cell_from_max`] gives them, at most one per row (#1615,
/// #1622)
pub(crate) fn y_axis_ticks(rows: u16, ticks: usize, range: AxisRange) -> Vec<(u16, f64)> {
    range.tick_points(ticks, (rows.saturating_sub(1), 1), true)
}

/// The ticks of an axis with about `ticks` intervals over `range` labeled
/// along `span + 1` columns from column `x`, on the nice values of the
/// range ([`AxisRange::tick_points`], #1691), at least `gap` columns
/// apart: each tick's column and value
pub(crate) fn x_axis_points(
    range: AxisRange,
    ticks: usize,
    (x, span): (u16, u16),
    gap: u16,
) -> Vec<(u16, f64)> {
    range
        .tick_points(ticks, (span, gap), false)
        .into_iter()
        .map(|(cell, value)| (x.saturating_add(cell), value))
        .collect()
}

/// The width of the widest Y label of `axis` over `range` on a plot of
/// `rows` rows, shown in full, in columns, for
/// [`PlotLayout`](crate::widget::data::chart::chart_common::plot::PlotLayout):
/// the column is widened to it, up to its cap (#1659)
pub(crate) fn y_axis_label_columns(rows: u16, axis: &Axis, range: AxisRange) -> u16 {
    let values: Vec<f64> = y_axis_ticks(rows, axis.ticks, range)
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    widest_label(|v, w, l| format_axis(&axis.format, v, w, l), &values)
}

/// Draw the Y labels of `axis` over `range` beside `plot`: tick `i` of
/// the axis's ticks, `max` on the top row and `min` on the bottom one, on
/// the row the grid and [`AxisRange::cell_from_max`] give it, at most one
/// per row (#1615, #1622), right-aligned in the `columns` columns from
/// column `x`. The axis is formatted together and a label is never cut: a
/// shorter notation, then a lone `…` (#1659). A label that would share a
/// cell with `cover` (the legend box) is left out (#1629).
pub(crate) fn render_chart_y_labels(
    ctx: &mut RenderContext,
    plot: Rect,
    (x, columns): (u16, u16),
    (axis, range): (&Axis, AxisRange),
    cover: Option<Rect>,
) {
    let style = Cell {
        fg: Some(axis.color),
        ..Cell::default()
    };
    let ticks = y_axis_ticks(plot.height, axis.ticks, range);
    let values: Vec<f64> = ticks.iter().map(|&(_, v)| v).collect();
    let labels = fit_column(
        |v, w, l| format_axis(&axis.format, v, w, l),
        &values,
        columns,
    );
    for ((cell, _), label) in ticks.into_iter().zip(labels) {
        let width = display_width_u16(&label).min(columns);
        let start = x.saturating_add(columns - width);
        if under_cover(cover, (start, plot.y + cell), width) {
            continue;
        }
        put_label(ctx, &label, (x, plot.y + cell), columns, true, style);
    }
}

/// Render Y axis labels on the left side, left-aligned in `label_width`
/// columns, on rows `area.y + 1` (`y_max`) to the last row of `area`
/// (`y_min`); a wider label is cut with `…`. When there are more ticks
/// than rows, a row shows one label and both ends are kept.
///
/// The `area` parameter uses **relative** coordinates.
#[deprecated(
    since = "3.18.0",
    note = "its rows (`area.y + 1` to the last row) match no chart's plot rows, so its labels do not line up with the marks (#1634)"
)]
pub fn render_y_axis_labels(
    ctx: &mut RenderContext,
    area: Rect,
    axis: &Axis,
    y_min: f64,
    y_max: f64,
    label_width: u16,
) {
    let rows = Rect {
        y: area.y.saturating_add(1),
        height: area.height.saturating_sub(1),
        ..area
    };
    let range = AxisRange {
        min: y_min,
        max: y_max,
    };
    render_chart_y_labels(ctx, rows, (area.x, label_width), (axis, range), None);
}

/// Draw the X labels of `axis` over `range` under `plot` on row `y`:
/// tick `i` of the axis's ticks on the column the grid and
/// [`AxisRange::cell`] give it, `min` on the first column and `max` on
/// the last, by [`render_value_x_labels`]; a label that would share a cell
/// with `cover` (the legend box) is left out (#1629)
pub(crate) fn render_chart_x_labels(
    ctx: &mut RenderContext,
    plot: Rect,
    row: (u16, (u16, u16)),
    (axis, range): (&Axis, AxisRange),
    cover: Option<Rect>,
) {
    let span = plot.width.saturating_sub(1);
    let style = Cell {
        fg: Some(axis.color),
        ..Cell::default()
    };
    render_value_x_labels(
        ctx,
        (plot.x, span),
        (range, axis.ticks, &axis.format),
        row,
        (style, cover),
    );
}

/// Draw the labels of an axis with `ticks` intervals over `range` along
/// `span + 1` columns from column `x` on row `y`, inside the columns
/// `bounds`, by the number-fit rule (#1659, [`fit_x_labels`]): formatted
/// together, centered on their ticks and moved inside the bounds, thinned
/// (both ends kept) before they are rounded, never cut (#1606, #1615,
/// #1623, #1631, #1633). A label that would share a cell with `cover` is
/// left out. Each cell is `style`.
pub(crate) fn render_value_x_labels(
    ctx: &mut RenderContext,
    (x, span): (u16, u16),
    (range, ticks, format): (AxisRange, usize, &AxisFormat),
    (y, bounds): (u16, (u16, u16)),
    (style, cover): (Cell, Option<Rect>),
) {
    let labels = fit_x_labels(
        |gap| x_axis_points(range, ticks, (x, span), gap),
        |v, w, l| format_axis(format, v, w, l),
        bounds,
    );
    draw_x_labels(ctx, &labels, y, style, cover);
}

/// Render X axis labels on the last row of `area`, for the chart area
/// [`calculate_chart_area`](super::calculate_chart_area) leaves after an
/// `x_offset`-column Y label column: `x_min` on its first column and
/// `x_max` on its last, at most one label per two columns, each centered
/// on its tick and cut with `…` so neighbors never overwrite each other.
/// Nothing is drawn when that row is above `y_offset`.
///
/// The `area` parameter uses **relative** coordinates.
pub fn render_x_axis_labels(
    ctx: &mut RenderContext,
    area: Rect,
    axis: &Axis,
    x_min: f64,
    x_max: f64,
    y_offset: u16,
    x_offset: u16,
) {
    if area.height == 0 {
        return;
    }
    let label_y = area.y + area.height - 1;
    if label_y < y_offset {
        return;
    }
    let chart_area = Rect {
        x: area.x.saturating_add(x_offset),
        width: area.width.saturating_sub(x_offset.saturating_add(1)),
        ..area
    };
    let right = area.x.saturating_add(area.width);
    let range = AxisRange {
        min: x_min,
        max: x_max,
    };
    render_chart_x_labels(
        ctx,
        chart_area,
        (label_y, (area.x, right)),
        (axis, range),
        None,
    );
}

/// Render axis title
///
/// The `area` parameter uses **relative** coordinates.
pub fn render_axis_title(
    ctx: &mut RenderContext,
    area: Rect,
    title: Option<&str>,
    color: Color,
    is_x_axis: bool,
) {
    let Some(title) = title else {
        return;
    };

    if is_x_axis {
        let title_y = area.y + area.height - 1;
        put_text_centered(ctx, title, (area.x, area.width), title_y, color);
    }
    // Y axis title rendering would go here (rotated text, not commonly needed)
}

/// Draw `text` centered in the `width` columns from column `x` on row `y`
/// in `color`, cut with `…` when it is wider (#1681)
pub(crate) fn put_text_centered(
    ctx: &mut RenderContext,
    text: &str,
    (x, width): (u16, u16),
    y: u16,
    color: Color,
) {
    let text = truncate_with_ellipsis(text, usize::from(width));
    let start = x + width.saturating_sub(display_width_u16(&text)) / 2;
    let mut dx: u16 = 0;
    for ch in text.chars() {
        let mut cell = Cell::new(ch);
        cell.fg = Some(color);
        ctx.set(start.saturating_add(dx), y, cell);
        dx = dx.saturating_add(char_width(ch) as u16);
    }
}
