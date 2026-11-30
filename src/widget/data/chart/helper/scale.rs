//! Chart value range and scale: the axis ranges of the shared plot model
//! and the value-to-grid mapping

use super::geometry::GridPoint;
use super::Chart;
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};

/// The X and Y ranges of a chart
pub(super) type Bounds = (AxisRange, AxisRange);

impl Chart {
    /// The X and Y ranges of the points whose coordinates are both
    /// finite: 0..1 without any, fixed bounds kept, a zero range widened,
    /// and the Y axis padded on its free ends (#990); finite however far
    /// apart the values are (#1672)
    pub(super) fn compute_bounds(&self) -> Bounds {
        let points = || {
            self.series
                .iter()
                .flat_map(|s| s.data.iter())
                .filter(|(x, y)| x.is_finite() && y.is_finite())
        };
        let x = AxisRange::new(points().map(|p| p.0), &self.x_axis, Padding::None);
        let y = AxisRange::new(points().map(|p| p.1), &self.y_axis, Padding::FreeEnds);
        (x, y)
    }

    /// Map a data point onto a `gw` x `gh` grid laid over the plot area.
    ///
    /// Returns fractional offsets: columns from the left edge and rows up from
    /// the bottom edge. Points inside the axis bounds land in
    /// `[0, gw - 1] x [0, gh - 1]`; points outside fall outside that range
    /// (they are clipped by `clip_segment` and `grid_contains`, never
    /// cast to `u16` unchecked).
    pub(super) fn grid_offset(x: f64, y: f64, bounds: Bounds, gw: u16, gh: u16) -> GridPoint {
        let (x_range, y_range) = bounds;
        (
            x_range.fraction(x) * (f64::from(gw) - 1.0),
            y_range.fraction(y) * (f64::from(gh) - 1.0),
        )
    }
}
