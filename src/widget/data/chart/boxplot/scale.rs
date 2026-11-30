//! Box plot value scale: the value bounds, the value-to-cell mapping and the notch interval

use super::group::BoxGroup;
use super::render::BoxPlotRender;
use super::BoxPlot;
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};

impl BoxPlot {
    /// The value range: the whiskers and outliers of every group, finite
    /// values only (0..1 without any, so an empty plot labels no `NaN`),
    /// fixed bounds kept, a zero range widened and the free ends padded,
    /// as every chart on the frame (#990)
    pub(super) fn compute_bounds(&self) -> AxisRange {
        let values: Vec<f64> = self
            .groups
            .iter()
            .filter_map(|group| group.get_stats(self.whisker_style))
            .flat_map(|stats| {
                let mut values = vec![stats.whisker_low, stats.whisker_high];
                values.extend(stats.outliers);
                values
            })
            .collect();
        AxisRange::new(values, &self.value_axis, Padding::FreeEnds)
    }
}

impl<'a> BoxPlotRender<'a> {
    /// The cell of `value` along `length` cells from the minimum, on the
    /// shared scale (#990): a value past an end goes on that end
    pub fn value_to_screen(&self, value: f64, length: u16) -> u16 {
        self.bounds.cell(value, length.saturating_sub(1))
    }

    /// The row of `value` in a vertical plot, the maximum on the top row:
    /// the row its value label has (#990)
    pub fn value_row(&self, value: f64) -> u16 {
        let area = self.chart_area;
        area.y
            + self
                .bounds
                .cell_from_max(value, area.height.saturating_sub(1))
    }

    /// The notch of a group: the approximate 95% confidence interval of the
    /// median, `median ± 1.57 * IQR / sqrt(n)`.
    ///
    /// `None` when notches are off, when the group was built from
    /// precomputed [`BoxStats`](super::BoxStats) (its sample size is
    /// unknown), or when the interval is empty.
    pub fn notch_bounds(&self, group: &BoxGroup, stats: &super::BoxStats) -> Option<(f64, f64)> {
        if !self.notched || group.stats.is_some() {
            return None;
        }
        let n = group.data.iter().filter(|v| v.is_finite()).count();
        if n == 0 {
            return None;
        }
        let half = 1.57 * (stats.q3 - stats.q1) / (n as f64).sqrt();
        (half > 0.0).then_some((stats.median - half, stats.median + half))
    }
}
