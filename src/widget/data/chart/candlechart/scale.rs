//! Price scale: the price range of the drawn candles and the row of a price,
//! on the shared plot model (#990)

use super::{Candle, CandleChart};
use crate::widget::data::chart::chart_common::plot::{AxisRange, Padding};
use crate::widget::data::chart::chart_common::Axis;

/// Whether every price of `candle` is finite: a candle with a NaN or an
/// infinite price is left out of the range and not drawn
pub(super) fn is_finite(candle: &Candle) -> bool {
    [candle.open, candle.high, candle.low, candle.close]
        .iter()
        .all(|v| v.is_finite())
}

impl CandleChart {
    /// The price range of the candles drawn (the raw candles, or their
    /// Heikin-Ashi form): their finite prices, the bounds
    /// [`price_range`](Self::price_range) fixes kept, and the free ends
    /// padded by 5% as on every chart of the frame
    pub(super) fn get_price_range(&self, candles: &[Candle]) -> AxisRange {
        let axis = Axis {
            min: self.min_price,
            max: self.max_price,
            ..Axis::default()
        };
        let prices = candles
            .iter()
            .filter(|c| is_finite(c))
            .flat_map(|c| [c.open, c.high, c.low, c.close]);
        AxisRange::new(prices, &axis, Padding::FreeEnds)
    }

    /// The chart row of `price`, counted down from the top: the cell
    /// [`AxisRange::cell_from_max`] gives, the row its label is on
    pub(super) fn price_to_row(&self, price: f64, range: AxisRange) -> usize {
        usize::from(range.cell_from_max(price, self.height.saturating_sub(1)))
    }
}
