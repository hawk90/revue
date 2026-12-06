//! Sampling the data: the value at a column (by the interpolation method)
//! and the color at a height (by the gradient)

use super::{Interpolation, Waveline};
use crate::style::Color;

impl Waveline {
    /// The height (0.0 = bottom, 1.0 = top) of a value in -1..1: values above
    /// 0 use the room above the baseline, values below it the room below, so
    /// 1.0 reaches the top and -1.0 the bottom for any baseline
    pub(super) fn height_ratio(&self, val: f64) -> f64 {
        let room = if val >= 0.0 {
            1.0 - self.baseline
        } else {
            self.baseline
        };
        self.baseline + val * room
    }

    pub(super) fn get_color(&self, ratio: f64) -> Color {
        if let Some(end) = self.gradient_color {
            let r = (self.color.r as f64 * (1.0 - ratio) + end.r as f64 * ratio).round() as u8;
            let g = (self.color.g as f64 * (1.0 - ratio) + end.g as f64 * ratio).round() as u8;
            let b = (self.color.b as f64 * (1.0 - ratio) + end.b as f64 * ratio).round() as u8;
            Color::rgb(r, g, b)
        } else {
            self.color
        }
    }

    /// The value at column `x` of `width`, by the interpolation method;
    /// `None` when the column draws nothing: it sits on a sample that is
    /// not finite or between two samples one of which is not, as Chart
    /// skips non-finite points (#1719). Interpolation never reads through
    /// such a sample: a curve treats a non-finite outer neighbor like the
    /// edge of the data.
    pub(super) fn get_interpolated_value(
        &self,
        data: &[f64],
        x: usize,
        width: usize,
    ) -> Option<f64> {
        if data.is_empty() {
            return Some(0.0);
        }
        let ratio = x as f64 / (width - 1).max(1) as f64;
        let idx = ratio * (data.len() - 1) as f64;
        let idx_floor = idx.floor() as usize;
        let idx_ceil = (idx_floor + 1).min(data.len() - 1);
        let t = idx - idx_floor as f64;

        let p1 = data[idx_floor];
        if !p1.is_finite() {
            return None;
        }
        // On a sample (or with Step), that sample alone
        if t == 0.0 || self.interpolation == Interpolation::Step {
            return Some(p1);
        }
        let p2 = data[idx_ceil];
        if !p2.is_finite() {
            return None;
        }

        let value = match self.interpolation {
            Interpolation::Linear | Interpolation::Step => p1 * (1.0 - t) + p2 * t,
            Interpolation::Bezier | Interpolation::CatmullRom => {
                // An outer neighbor past the data or not finite is the
                // segment's own end
                let p0 = Some(data[idx_floor.saturating_sub(1)])
                    .filter(|v| v.is_finite())
                    .unwrap_or(p1);
                let p3 = Some(data[(idx_ceil + 1).min(data.len() - 1)])
                    .filter(|v| v.is_finite())
                    .unwrap_or(p2);

                let t2 = t * t;
                let t3 = t2 * t;

                0.5 * ((2.0 * p1)
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
            }
        };
        // Huge finite samples can overflow the curve to NaN
        (!value.is_nan()).then_some(value)
    }
}
