//! Box plot drawing state: the groups, bounds and plot area shared by the boxes and axes

use super::group::BoxGroup;
use super::stats::WhiskerStyle;
use crate::layout::Rect;
use crate::style::Color;
use crate::widget::data::chart::chart_common::plot::AxisRange;
use crate::widget::data::chart::chart_common::{Axis, ChartGrid};
use crate::widget::data::chart::chart_render::{fit_items, render_grid_lines};
use crate::widget::traits::RenderContext;

/// Box plot rendering state
pub struct BoxPlotRender<'a> {
    /// Box groups
    pub groups: &'a [BoxGroup],
    /// The value range
    pub bounds: AxisRange,
    pub chart_area: Rect,
    pub box_width: f64,
    pub whisker_style: WhiskerStyle,
    pub show_outliers: bool,
    /// Pinch each box in around the median's confidence interval
    pub notched: bool,
    pub group_count: usize,
}

impl<'a> BoxPlotRender<'a> {
    /// Create new render state
    pub fn new(
        groups: &'a [BoxGroup],
        bounds: AxisRange,
        chart_area: Rect,
        box_width: f64,
        whisker_style: WhiskerStyle,
        show_outliers: bool,
        notched: bool,
    ) -> Self {
        Self {
            groups,
            bounds,
            chart_area,
            box_width,
            whisker_style,
            show_outliers,
            notched,
            group_count: groups.len(),
        }
    }

    /// The groups along `extent` cells of the category axis: how many are
    /// drawn, the band each one gets, and, when groups are left out, the
    /// offset of the cell that shows `…`. Every group needs a cell; when
    /// they do not all get one, each drawn group gets one and the last cell
    /// shows `…`.
    pub fn group_bands(&self, extent: u16) -> (usize, u16, Option<u16>) {
        let (shown, marker) = fit_items(self.group_count, 1, 1, extent);
        let band = match (marker, shown) {
            (None, 1..) => extent / shown as u16,
            _ => 1,
        };
        (shown, band, marker)
    }

    /// Get color for group at index
    pub fn group_color(
        &self,
        index: usize,
        colors: &crate::widget::data::chart::chart_common::ColorScheme,
    ) -> Color {
        self.groups
            .get(index)
            .and_then(|g| g.color)
            .unwrap_or_else(|| colors.get(index))
    }

    /// Draw the grid `grid` turns on, under the boxes: its lines on the
    /// value ticks' cells (the value labels' rows, or columns for a
    /// horizontal plot) and on the groups' centers
    pub fn render_grid(
        &self,
        ctx: &mut RenderContext,
        grid: &ChartGrid,
        value_axis: &Axis,
        horizontal: bool,
    ) {
        let chart = self.chart_area;
        let (value_extent, group_extent) = if horizontal {
            (chart.width, chart.height)
        } else {
            (chart.height, chart.width)
        };
        let values: Vec<u16> = self
            .bounds
            .ticks(value_axis, value_extent.saturating_sub(1), 1, !horizontal)
            .iter()
            .map(|tick| tick.cell)
            .collect();
        let (shown, band, _) = self.group_bands(group_extent);
        let groups: Vec<u16> = (0..shown)
            .map(|i| (i as u16).saturating_mul(band).saturating_add(band / 2))
            .collect();
        let (columns, rows) = if horizontal {
            (values, groups)
        } else {
            (groups, values)
        };
        render_grid_lines(ctx, chart, grid, &columns, &rows);
    }
}
