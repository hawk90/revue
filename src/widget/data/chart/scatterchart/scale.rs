//! ScatterChart value range and scale: the axis ranges of the shared plot
//! model and the value-to-cell mapping

use super::ScatterChart;
use crate::layout::Rect;
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};

/// ScatterChart pads both ends of each axis by 5% of its range, or of 1
/// when the range is smaller, fixed ends included
const SCATTER_PADDING: Padding = Padding {
    fraction: 0.05,
    min_range: 1.0,
    fixed_ends: true,
};

impl ScatterChart {
    /// The X and Y ranges of the points: finite values only, 0..1 with no
    /// points, a zero range widened, then padded (#1628)
    pub(super) fn compute_bounds(&self) -> (AxisRange, AxisRange) {
        let points = || self.series.iter().flat_map(|s| s.data.iter());
        let x = AxisRange::new(points().map(|p| p.0), &self.x_axis, SCATTER_PADDING);
        let y = AxisRange::new(points().map(|p| p.1), &self.y_axis, SCATTER_PADDING);
        (x, y)
    }

    /// Map data coordinates to screen coordinates (relative): the cells
    /// [`AxisRange::cell`] gives, `x_min` on the first column and `y_max`
    /// on the top row, the same cells as the grid lines and tick labels
    /// (#1622). A point outside fixed bounds goes on the edge of the chart.
    pub(super) fn map_to_screen(
        &self,
        (x, y): (f64, f64),
        (x_range, y_range): (AxisRange, AxisRange),
        chart_area: Rect,
    ) -> (u16, u16) {
        let columns = chart_area.width.saturating_sub(1);
        let rows = chart_area.height.saturating_sub(1);
        (
            chart_area.x + x_range.cell(x, columns),
            chart_area.y + y_range.cell_from_max(y, rows),
        )
    }
}
