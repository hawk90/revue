//! Chart axes: grid lines, tick labels and axis titles

use super::labels::{put_label, put_x_labels, under_cover, x_label_slot};
use crate::layout::Rect;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::char_width;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::{label_ticks, AxisRange, Tick};
use crate::widget::data::chart::chart_common::{Axis, ChartGrid};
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
/// the lines sit on its labels.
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
    let bottom = chart_area.y + chart_area.height - 1;

    if grid.x {
        // Vertical grid lines
        for &offset in columns.iter().filter(|&&c| c < chart_area.width) {
            let x = chart_area.x + offset;
            for y in chart_area.y..=bottom {
                let ch = if y == bottom { '┴' } else { '│' };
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
                let ch = if x == chart_area.x { '├' } else { '─' };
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

/// The width of the widest Y label of `axis` over `range` on a plot of
/// `rows` rows, in columns, for [`PlotLayout`](crate::widget::data::chart::chart_common::plot::PlotLayout)
pub(crate) fn y_axis_label_columns(rows: u16, axis: &Axis, range: AxisRange) -> u16 {
    range
        .ticks(axis, rows.saturating_sub(1), 1, true)
        .iter()
        .map(|tick| display_width_u16(&tick.label))
        .max()
        .unwrap_or(0)
}

/// Draw the Y labels of `axis` over `range` beside `plot`: tick `i` of
/// the axis's ticks, `max` on the top row and `min` on the bottom one, on
/// the row the grid and [`AxisRange::cell_from_max`] give it, at most one
/// per row (#1615, #1622), left-aligned in the `columns` columns from
/// column `x`; a wider label is cut with `…`. A label that would share a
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
    for tick in range.ticks(axis, plot.height.saturating_sub(1), 1, true) {
        let width = display_width_u16(&tick.label).min(columns);
        if under_cover(cover, (x, plot.y + tick.cell), width) {
            continue;
        }
        put_label(
            ctx,
            &tick.label,
            (x, plot.y + tick.cell),
            columns,
            false,
            style,
        );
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
/// the last, at most one label per two columns, each centered on its
/// tick and cut with `…` to the columns between labeled ticks less one,
/// inside the columns `bounds` (#1606, #1615, #1622, #1623); a label that
/// would share a cell with `cover` (the legend box) is left out (#1629)
pub(crate) fn render_chart_x_labels(
    ctx: &mut RenderContext,
    plot: Rect,
    row: (u16, (u16, u16)),
    (axis, range): (&Axis, AxisRange),
    cover: Option<Rect>,
) {
    let span = plot.width.saturating_sub(1);
    let ticks = range.ticks(axis, span, 2, false);
    let style = Cell {
        fg: Some(axis.color),
        ..Cell::default()
    };
    render_x_tick_labels(ctx, (plot.x, span), &ticks, row, style, cover);
}

/// Draw `ticks` (along `span + 1` columns from column `x`) as X labels on
/// row `y`, inside the columns `bounds`, each centered on its tick and cut
/// with `…` to the columns between labeled ticks less one; a label that
/// would share a cell with `cover` is left out
pub(crate) fn render_x_tick_labels(
    ctx: &mut RenderContext,
    (x, span): (u16, u16),
    ticks: &[Tick],
    row: (u16, (u16, u16)),
    style: Cell,
    cover: Option<Rect>,
) {
    let cells: Vec<(usize, u16)> = ticks.iter().map(|tick| (0, tick.cell)).collect();
    let slot = x_label_slot(&cells, span);
    let labels = ticks.iter().map(|tick| (x + tick.cell, tick.label.clone()));
    put_x_labels(ctx, labels, row, slot, style, cover);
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
        let title_x = area.x + (area.width.saturating_sub(display_width_u16(title))) / 2;
        let title_y = area.y + area.height - 1;
        let right_edge = area.x.saturating_add(area.width);
        let mut dx: u16 = 0;
        for ch in title.chars() {
            let x = title_x.saturating_add(dx);
            if x >= right_edge {
                break;
            }
            let mut cell = Cell::new(ch);
            cell.fg = Some(color);
            ctx.set(x, title_y, cell);
            dx = dx.saturating_add(char_width(ch) as u16);
        }
    }
    // Y axis title rendering would go here (rotated text, not commonly needed)
}
