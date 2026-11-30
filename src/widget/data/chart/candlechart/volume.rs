//! Volume bars under the candles

use super::{Candle, CandleChart};
use crate::style::Color;

/// A candle's volume, 0 when it has none or one that is not a finite
/// positive number
fn volume(candle: &Candle) -> f64 {
    candle
        .volume
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(0.0)
}

impl CandleChart {
    /// The rows (`volume_height` of them) each volume bar fills, counted
    /// up from the bottom, with its color: one item per candle. `None` when
    /// no candle has a volume above 0
    pub(super) fn volume_bars(&self, candles: &[Candle]) -> Option<Vec<(u16, Color)>> {
        let max_vol = candles.iter().map(volume).fold(0.0f64, f64::max);
        if max_vol <= 0.0 {
            return None;
        }
        let bars = candles
            .iter()
            .map(|candle| {
                let rows = ((volume(candle) / max_vol) * f64::from(self.volume_height)) as u16;
                let color = if candle.is_bullish() {
                    Color::rgb(0, 100, 0)
                } else {
                    Color::rgb(100, 0, 0)
                };
                (rows, color)
            })
            .collect();
        Some(bars)
    }
}
