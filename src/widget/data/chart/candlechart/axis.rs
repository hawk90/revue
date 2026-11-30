//! Price axis: the labeled prices on the top, middle and bottom rows,
//! formatted together to fit one label column (#990, #1659)

use super::CandleChart;
use crate::utils::number_fit::format_set;
use crate::utils::unicode::display_width_u16;
use crate::widget::data::chart::chart_common::plot::{label_ticks, AxisRange};

/// The intervals of the price axis: a label on the top, middle and bottom
/// rows
const PRICE_TICKS: usize = 2;

/// A width every price fits in full
const FULL_WIDTH: usize = u16::MAX as usize;

impl CandleChart {
    /// The labeled prices: each with its row, down from the top, the row
    /// [`AxisRange::cell_from_max`] puts that price on. One row has room
    /// for one label, the highest price
    fn price_ticks(&self, range: AxisRange) -> Vec<(u16, f64)> {
        if self.height == 0 {
            return Vec::new();
        }
        label_ticks(PRICE_TICKS, self.height - 1, 1)
            .into_iter()
            .map(|(i, row)| (row, range.tick_value(PRICE_TICKS - i, PRICE_TICKS)))
            .collect()
    }

    /// The price labels in `width` columns, each with its row: the prices
    /// formatted together with the chart's `precision` (never rounded
    /// away), in short notation or as a lone `…` when they do not fit
    pub(super) fn price_labels(&self, range: AxisRange, width: usize) -> Vec<(u16, String)> {
        let ticks = self.price_ticks(range);
        let values: Vec<f64> = ticks.iter().map(|&(_, v)| v).collect();
        let labels = format_set(&values, width, Some(self.precision));
        ticks.into_iter().map(|(row, _)| row).zip(labels).collect()
    }

    /// The width of the widest price label shown in full, in columns; 0
    /// without the axis
    pub(super) fn price_label_columns(&self, range: AxisRange) -> u16 {
        if !self.show_axis {
            return 0;
        }
        self.price_labels(range, FULL_WIDTH)
            .iter()
            .map(|(_, label)| display_width_u16(label))
            .max()
            .unwrap_or(0)
    }
}
