//! The plot model the axis charts share (#990): the value range of an
//! axis, the value-to-cell scale, the ticks and their labels, and the plot
//! area left once the title, labels and axis titles have their cells.
//!
//! `chart_render` draws the frame from it; a chart draws only its marks,
//! on the cells [`AxisRange::cell`] gives.

use super::Axis;
use crate::layout::Rect;

// ============================================================================
// Bounds
// ============================================================================

/// Whether a chart pads the ends of an axis past its data. One rule for
/// every chart on the frame: 5% of the range (after a zero range is
/// widened) past each end that is not fixed by [`Axis::min`] /
/// [`Axis::max`]; each chart chooses which of its axes are padded (#990)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Padding {
    /// No padding: the axis ends on the data, or on its fixed bounds
    None,
    /// 5% of the range past each end that is not fixed
    FreeEnds,
}

/// The part of the range [`Padding::FreeEnds`] adds past each free end
const PAD_FRACTION: f64 = 0.05;

/// The value range of one axis, `min < max`, both finite
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AxisRange {
    /// The value on the first cell
    pub min: f64,
    /// The value on the last cell
    pub max: f64,
}

/// `value + by`, kept finite: past `f64::MAX` it stays at the end
fn add_finite(value: f64, by: f64) -> f64 {
    (value + by).clamp(-f64::MAX, f64::MAX)
}

/// The unit a zero range at `value` is widened by: 1, or for a value so
/// large that adding 1 changes nothing, a few of its last digits
fn widen_unit(value: f64) -> f64 {
    1f64.max(value.abs() * f64::EPSILON * 4.0)
}

impl AxisRange {
    /// The range of `values` on `axis`:
    ///
    /// - non-finite values are dropped, and so is a non-finite fixed bound;
    /// - no value at all gives 0..1, as Chart does;
    /// - a fixed bound is kept, and the end that is not fixed gives way to
    ///   it when the data lies past it; two fixed bounds the wrong way
    ///   round are swapped;
    /// - a zero range is widened by half a unit each way, or by one unit
    ///   on the end that is not fixed;
    /// - then `padding` is added;
    /// - both ends stay finite, however far apart the values are (#1672).
    pub(crate) fn new(
        values: impl IntoIterator<Item = f64>,
        axis: &Axis,
        padding: Padding,
    ) -> Self {
        let data = values.into_iter().filter(|v| v.is_finite()).fold(
            None,
            |acc: Option<(f64, f64)>, v| match acc {
                None => Some((v, v)),
                Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
            },
        );
        let fixed_min = axis.min.filter(|v| v.is_finite());
        let fixed_max = axis.max.filter(|v| v.is_finite());
        let (mut min, mut max) = match (fixed_min, fixed_max, data) {
            (Some(a), Some(b), _) => (a.min(b), a.max(b)),
            (Some(a), None, Some((_, hi))) => (a, hi),
            (None, Some(b), Some((lo, _))) => (lo, b),
            (Some(a), None, None) => (a, a),
            (None, Some(b), None) => (b, b),
            (None, None, Some(d)) => d,
            (None, None, None) => (0.0, 1.0),
        };
        // A fixed bound past the data leaves `max <= min`: the end that is
        // not fixed gives way to it, as for a zero range
        if max <= min {
            let unit = widen_unit(min);
            match (fixed_min.is_some(), fixed_max.is_some()) {
                (true, false) => max = add_finite(min, unit),
                (false, true) => min = add_finite(max, -unit),
                _ => {
                    let (lo, hi) = (add_finite(min, -unit / 2.0), add_finite(max, unit / 2.0));
                    (min, max) = (lo, hi);
                }
            }
            // At `f64::MAX` the end that would pass it stays: the other
            // end moves instead
            if max <= min {
                min = add_finite(max, -unit);
            }
        }
        if padding == Padding::FreeEnds {
            // Data near `f64::MAX` at both ends spans more than an f64
            // holds: half of each end does not overflow (#1672)
            let range = max - min;
            let pad = if range.is_finite() {
                range * PAD_FRACTION
            } else {
                (max / 2.0 - min / 2.0) * (2.0 * PAD_FRACTION)
            };
            if fixed_min.is_none() {
                min = add_finite(min, -pad);
            }
            if fixed_max.is_none() {
                max = add_finite(max, pad);
            }
        }
        Self { min, max }
    }

    /// Where `value` lies along the range, 0 at `min` and 1 at `max`, and
    /// past those for a value outside it; NaN only for a NaN value. A
    /// range wider than an f64 holds is measured in halves (#1672).
    pub(crate) fn fraction(&self, value: f64) -> f64 {
        range_fraction(value, self.min, self.max).unwrap_or(0.0)
    }

    // ========================================================================
    // Scale
    // ========================================================================

    /// The cell of `value` along `span + 1` cells, `min` on cell 0 and
    /// `max` on cell `span`; a value past an end goes on that end
    pub(crate) fn cell(&self, value: f64, span: u16) -> u16 {
        axis_cell(value, self.min, self.max, span)
    }

    /// [`cell`](Self::cell) counted from the other end: `max` on cell 0,
    /// as rows count down from the top
    pub(crate) fn cell_from_max(&self, value: f64, span: u16) -> u16 {
        axis_cell(-value, -self.max, -self.min, span)
    }

    /// The cell of `value`, or `None` when it lies outside the range
    pub(crate) fn cell_within(&self, value: f64, span: u16) -> Option<u16> {
        (self.min..=self.max)
            .contains(&value)
            .then(|| self.cell(value, span))
    }

    /// The value of tick `i` of `ticks` (at least one), `min` at tick 0
    /// and `max` at tick `ticks`, finite however wide the range (#1672)
    pub(crate) fn tick_value(&self, i: usize, ticks: usize) -> f64 {
        let t = i as f64 / ticks.max(1) as f64;
        let range = self.max - self.min;
        if range.is_finite() {
            self.min + range * t
        } else {
            self.min * (1.0 - t) + self.max * t
        }
    }

    // ========================================================================
    // Ticks
    // ========================================================================

    /// The labeled ticks of `axis` along `span + 1` cells, at most one per
    /// `gap` cells and both ends kept ([`label_ticks`]), each with its
    /// cell and its [`Axis::format_value`] label. With `from_max`, cell 0
    /// is `max`, as for rows counted down from the top.
    pub(crate) fn ticks(&self, axis: &Axis, span: u16, gap: u16, from_max: bool) -> Vec<Tick> {
        self.ticks_with(axis.ticks, (span, gap), from_max, |v| axis.format_value(v))
    }

    /// [`ticks`](Self::ticks) with `ticks` intervals and each label made
    /// by `format`, for a chart that formats its labels its own way
    pub(crate) fn ticks_with(
        &self,
        ticks: usize,
        (span, gap): (u16, u16),
        from_max: bool,
        format: impl Fn(f64) -> String,
    ) -> Vec<Tick> {
        let ticks = ticks.max(1);
        label_ticks(ticks, span, gap)
            .into_iter()
            .map(|(i, cell)| {
                let i = if from_max { ticks - i } else { i };
                Tick {
                    cell,
                    label: format(self.tick_value(i, ticks)),
                }
            })
            .collect()
    }
}

/// A labeled tick: its cell along the axis and its label
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tick {
    /// The cell, from the first end of the axis
    pub cell: u16,
    /// The label
    pub label: String,
}

/// The cell of `value` along an axis from `min` (cell 0) to `max` (cell
/// `span`, the cells less one, so both ends are on the chart): the one
/// mapping the grid, the tick labels and the marks share (#1622). Tick `i`
/// of `n`, at `min + (max - min) * i / n`, lands on cell `i * span / n`,
/// the cell [`label_ticks`] gives it; a value past an end goes on that
/// end, and an empty or non-finite range puts every value on cell 0.
pub(crate) fn axis_cell(value: f64, min: f64, max: f64, span: u16) -> u16 {
    let Some(ratio) = range_fraction(value, min, max) else {
        return 0;
    };
    let ratio = ratio.clamp(0.0, 1.0);
    // A tick value can come back a hair under its cell after rounding
    let cell = (ratio * f64::from(span) + 1e-9).floor();
    (cell as u16).min(span)
}

/// Where `value` lies from `min` (0) to `max` (1), `None` for an empty or
/// non-finite range or a NaN value. A range past `f64::MAX` between two
/// finite ends is measured in halves, which do not overflow (#1672).
fn range_fraction(value: f64, min: f64, max: f64) -> Option<f64> {
    if !(min.is_finite() && max.is_finite() && max > min) {
        return None;
    }
    let range = max - min;
    let fraction = if range.is_finite() {
        (value - min) / range
    } else {
        (value / 2.0 - min / 2.0) / (max / 2.0 - min / 2.0)
    };
    (!fraction.is_nan()).then_some(fraction)
}

/// The ticks `0..=ticks` to label along an axis whose ends are `span` cells
/// apart, tick `i` at cell `i * span / ticks` (`ticks` is at least one);
/// each item is a tick and its cell, from the first end to the last.
///
/// Labels closer than `gap` cells would overwrite each other, so a tick is
/// kept only `gap` cells or more past the one kept before it, and the last
/// tick always is, in place of a kept one closer than `gap` to it: at most
/// one label per `gap` cells, with both ends (#1615). The loop runs once per
/// kept tick, so a huge tick count costs no more than the cells (#1616).
/// When `span` is under `gap` there is room for one label, the first.
pub(crate) fn label_ticks(ticks: usize, span: u16, gap: u16) -> Vec<(usize, u16)> {
    let ticks = ticks.max(1);
    let gap = gap.max(1);
    if span < gap {
        return vec![(0, 0)];
    }
    let mut kept = vec![(0usize, 0u16)];
    loop {
        let (_, last) = kept[kept.len() - 1];
        // The first tick at or past `last + gap`: tick `i` is at or past
        // cell `c` when `i * span / ticks >= c`, that is `i >= c * ticks / span`
        let target = u128::from(last) + u128::from(gap);
        let i = (target * ticks as u128).div_ceil(u128::from(span));
        if i >= ticks as u128 {
            break;
        }
        let i = i as usize;
        kept.push((i, tick_cell(i, span, ticks)));
    }
    while kept.len() > 1 && span - kept[kept.len() - 1].1 < gap {
        kept.pop();
    }
    kept.push((ticks, span));
    kept
}

/// The cell of tick `i` of `ticks` (at least one) along `span` cells,
/// computed wide so many ticks do not overflow
fn tick_cell(i: usize, span: u16, ticks: usize) -> u16 {
    (i as u128 * u128::from(span) / ticks.max(1) as u128) as u16
}

// ============================================================================
// Layout
// ============================================================================

/// Where the parts of an axis chart go in its area: a title row on top,
/// a Y label column on the left with a gap column after it, and under the
/// plot the X label row and the X title row. By default
/// ([`PlotLayout::new`]) one free column is left on the right and one free
/// row between the plot and the X labels ([`PlotParts`])
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PlotLayout {
    /// The plot: the cells the marks, grid lines and ticks are on
    pub plot: Rect,
    /// The title row, when there is a title
    pub title_row: Option<u16>,
    /// The Y label column: its first column and its width, the gap
    /// column after it not included
    pub y_labels: (u16, u16),
    /// The X label row
    pub x_label_row: u16,
    /// The X axis title row, when there is an X title
    pub x_title_row: Option<u16>,
}

/// The parts of the frame a chart has, for [`PlotLayout::with_parts`]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PlotParts {
    /// A title row on top
    pub title: bool,
    /// An X axis title row at the bottom
    pub x_title: bool,
    /// A free row between the plot and the X labels
    pub gap_row: bool,
    /// A free column right of the plot
    pub right_gap: bool,
}

impl PlotLayout {
    /// The layout of `area`, with the free row under the plot and the
    /// free column right of it. `y_label_columns(rows)` is the width of
    /// the widest Y label of a plot `rows` rows tall; the column is that
    /// wide, at most a third of the area ([`y_label_column`]).
    pub(crate) fn new(
        area: Rect,
        title: bool,
        x_title: bool,
        y_label_columns: impl FnOnce(u16) -> u16,
    ) -> Self {
        let parts = PlotParts {
            title,
            x_title,
            gap_row: true,
            right_gap: true,
        };
        Self::with_parts(area, parts, y_label_columns)
    }

    /// The layout of `area` with the parts `parts` names, as
    /// [`new`](Self::new)
    pub(crate) fn with_parts(
        area: Rect,
        parts: PlotParts,
        y_label_columns: impl FnOnce(u16) -> u16,
    ) -> Self {
        let title_rows = u16::from(parts.title);
        let x_title_rows = u16::from(parts.x_title);
        // The free row (when there is one) and the X label row under the
        // plot
        let below = u16::from(parts.gap_row) + 1 + x_title_rows;
        let height = area.height.saturating_sub(title_rows + below);
        let column = y_label_column(y_label_columns(height), area.width);
        let bottom = area.y + area.height.saturating_sub(1);
        Self {
            plot: Rect {
                x: area.x + column,
                y: area.y + title_rows,
                width: area
                    .width
                    .saturating_sub(column + u16::from(parts.right_gap)),
                height,
            },
            title_row: parts.title.then_some(area.y),
            y_labels: (area.x, column.saturating_sub(1)),
            x_label_row: bottom.saturating_sub(x_title_rows),
            x_title_row: parts.x_title.then_some(bottom),
        }
    }
}

/// The Y label column and the gap after it, in columns: as wide as the
/// widest label (`widest` columns), at most a third of `area_width` as for
/// the horizontal BarChart's labels, and one column apart from the plot.
/// A label wider than the column is cut with `…` (#1606, #1614).
pub(crate) fn y_label_column(widest: u16, area_width: u16) -> u16 {
    widest.min(area_width / 3).saturating_add(1)
}
