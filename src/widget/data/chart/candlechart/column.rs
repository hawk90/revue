//! One candle drawn as a column of cells, in each chart style

use super::scale::is_finite;
use super::{Candle, CandleChart, ChartStyle};
use crate::style::Color;
use crate::widget::data::chart::chart_common::plot::AxisRange;

impl CandleChart {
    /// The cells of one candle, top to bottom, `None` where it draws
    /// nothing: all `None` for a candle with a non-finite price
    pub(super) fn render_candle(
        &self,
        candle: &Candle,
        range: AxisRange,
    ) -> Vec<Option<(char, Color)>> {
        let mut column = vec![None; self.height as usize];
        if self.height == 0 || !is_finite(candle) {
            return column;
        }

        let high_row = self.price_to_row(candle.high, range);
        let low_row = self.price_to_row(candle.low, range);
        let open_row = self.price_to_row(candle.open, range);
        let close_row = self.price_to_row(candle.close, range);

        let body_top = open_row.min(close_row);
        let body_bottom = open_row.max(close_row);

        let color = if candle.is_bullish() {
            self.bullish_color
        } else {
            self.bearish_color
        };

        match self.style {
            ChartStyle::Candle | ChartStyle::HeikinAshi => {
                // Upper wick
                for row in high_row..body_top {
                    column[row] = Some(('│', self.wick_color));
                }

                // Body
                for row in body_top..=body_bottom {
                    column[row] = Some(('█', color));
                }

                // Lower wick
                for row in (body_bottom + 1)..=low_row {
                    column[row] = Some(('│', self.wick_color));
                }
            }
            ChartStyle::Ohlc => {
                // Vertical line
                for row in high_row..=low_row {
                    column[row] = Some(('│', color));
                }
                // Open tick (left)
                if open_row < self.height as usize {
                    column[open_row] = Some(('├', color));
                }
                // Close tick (right)
                if close_row < self.height as usize {
                    column[close_row] = Some(('┤', color));
                }
            }
            ChartStyle::Hollow => {
                // Upper wick
                for row in high_row..body_top {
                    column[row] = Some(('│', self.wick_color));
                }

                // Body (hollow if bullish, filled if bearish)
                if candle.is_bullish() {
                    if body_top == body_bottom {
                        column[body_top] = Some(('─', color));
                    } else {
                        column[body_top] = Some(('┌', color));
                        column[body_bottom] = Some(('└', color));
                        for row in (body_top + 1)..body_bottom {
                            column[row] = Some(('│', color));
                        }
                    }
                } else {
                    for row in body_top..=body_bottom {
                        column[row] = Some(('█', color));
                    }
                }

                // Lower wick
                for row in (body_bottom + 1)..=low_row {
                    column[row] = Some(('│', self.wick_color));
                }
            }
        }

        column
    }
}
