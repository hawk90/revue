//! The time and value ranges the plot spans

use super::types::TimeRange as Range;
use super::TimeSeries;
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};
use crate::widget::data::chart::chart_common::Axis;

/// The value axis pads each end that is not fixed by 5% of the range, the
/// rule every chart on the shared frame follows
const VALUE_PADDING: Padding = Padding {
    fraction: 0.05,
    min_range: 0.0,
    fixed_ends: false,
};

impl TimeSeries {
    /// Get time bounds for the current time range
    ///
    /// The `Last*` ranges end at
    /// [`clock::wall_now`](crate::utils::clock::wall_now).
    pub fn get_time_bounds(&self) -> (u64, u64) {
        let now = super::types::unix_now();

        match self.time_range {
            Range::All => {
                let mut min_ts = u64::MAX;
                let mut max_ts = 0u64;
                for series in &self.series {
                    for point in &series.points {
                        min_ts = min_ts.min(point.timestamp);
                        max_ts = max_ts.max(point.timestamp);
                    }
                }
                if min_ts == u64::MAX {
                    (now.saturating_sub(3600), now)
                } else {
                    (min_ts, max_ts)
                }
            }
            Range::LastSeconds(s) => (now.saturating_sub(s), now),
            Range::LastMinutes(m) => (now.saturating_sub(m * 60), now),
            Range::LastHours(h) => (now.saturating_sub(h * 3600), now),
            Range::LastDays(d) => (now.saturating_sub(d * 86400), now),
            Range::Range { start, end } => (start, end),
        }
    }

    /// Get value bounds for the current data
    ///
    /// The range of the finite values inside the time range, 0..100 when
    /// there are none, on the shared plot model (#990): a `y_min` or
    /// `y_max` is kept and the other end gives way to it when the data lies
    /// past it, a zero range is widened, and each end that is not fixed is
    /// padded by 5% of the range.
    pub fn get_value_bounds(&self) -> (f64, f64) {
        let range = self.value_axis();
        (range.min, range.max)
    }

    /// The value axis range, see [`get_value_bounds`](Self::get_value_bounds)
    pub(super) fn value_axis(&self) -> AxisRange {
        let (time_min, time_max) = self.time_window();
        let values = || {
            self.series
                .iter()
                .flat_map(|s| s.points.iter())
                .filter(|p| p.timestamp >= time_min && p.timestamp <= time_max)
                .map(|p| p.value)
                .filter(|v| v.is_finite())
        };
        let axis = Axis {
            min: self.y_min,
            max: self.y_max,
            ..Axis::default()
        };
        if values().next().is_some() {
            AxisRange::new(values(), &axis, VALUE_PADDING)
        } else {
            AxisRange::new([0.0, 100.0], &axis, VALUE_PADDING)
        }
    }

    /// The first and last timestamps shown, in order
    fn time_window(&self) -> (u64, u64) {
        let (a, b) = self.get_time_bounds();
        (a.min(b), a.max(b))
    }

    /// The time axis range over [`get_time_bounds`](Self::get_time_bounds)
    /// taken in order, a single instant widened by half a second each way
    /// so it lands in the middle, and that window itself
    pub(super) fn time_axis(&self) -> (AxisRange, (u64, u64)) {
        let (min, max) = self.time_window();
        let axis = Axis {
            min: Some(min as f64),
            max: Some(max as f64),
            ..Axis::default()
        };
        (AxisRange::new([], &axis, Padding::NONE), (min, max))
    }
}
