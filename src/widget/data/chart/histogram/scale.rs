//! Histogram value scale: the bin range, the largest bar value and each
//! bin's value

use super::{Histogram, HistogramBin};
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};

impl Histogram {
    /// The range of the bin axis, from the first bin's start to the last
    /// bin's end, a zero range widened (#990); `None` without bins. The
    /// X axis's `min` / `max` set the range shown instead, the bins
    /// unchanged (as matplotlib's `set_xlim`)
    pub(super) fn bin_range(&self) -> Option<AxisRange> {
        let first = self.bins.first()?;
        let last = self.bins.last()?;
        Some(AxisRange::new(
            [first.start, last.end],
            &self.x_axis,
            Padding::None,
        ))
    }

    /// The cells `bin` covers along the bin axis of `span + 1` cells: from
    /// its start's cell to the next bin's, a bin reaching the range's end
    /// through the last cell, at least one; the same cells as the bin
    /// labels (#1627). `None` for a bin outside the range shown, and a bin
    /// partly outside it covers only its cells inside.
    pub(super) fn bin_cells(
        &self,
        bin: &HistogramBin,
        range: AxisRange,
        span: u16,
    ) -> Option<(u16, u16)> {
        let outside = bin.end < range.min
            || bin.start > range.max
            || (bin.end == range.min && bin.start < bin.end);
        if outside {
            return None;
        }
        let start = range.cell(bin.start, span);
        let end = range.cell(bin.end, span);
        let end = if bin.end >= range.max { end + 1 } else { end };
        Some((start, end.saturating_sub(start).max(1)))
    }

    /// The value of the tallest bar, which fills the plot: 1 for a
    /// cumulative histogram, else the largest density or count (1 when
    /// there is none above 0)
    pub(super) fn max_value(&self) -> f64 {
        if self.cumulative {
            1.0
        } else if self.density {
            let max = self.bins.iter().map(|b| b.density).fold(0.0, f64::max);
            if max > 0.0 && max.is_finite() {
                max
            } else {
                1.0
            }
        } else {
            self.bins.iter().map(|b| b.count).max().unwrap_or(1) as f64
        }
    }

    /// Get bin value based on settings
    pub(super) fn bin_value(&self, bin: &HistogramBin, cumulative_sum: f64) -> f64 {
        if self.cumulative {
            cumulative_sum
        } else if self.density {
            bin.density
        } else {
            bin.count as f64
        }
    }

    /// The cells a bar of `value` fills along `cells` cells, the maximum
    /// filling all of them: the one mapping the bars and the count labels
    /// share (#1624)
    pub(super) fn bar_cells(&self, value: f64, cells: u16) -> u16 {
        (((value / self.max_value()) * f64::from(cells)) as u16).min(cells)
    }
}
