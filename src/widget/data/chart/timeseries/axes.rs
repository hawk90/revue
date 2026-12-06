//! Axes: the grid, the value labels beside it and the time labels under
//! the plot, on the rows and columns of the shared plot scale (#990)

use super::types::TimeFormat as Format;
use super::view::Plot;
use super::TimeSeries;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::number_fit::{fit_first, fit_time};
use crate::widget::data::chart::chart_common::plot::{label_ticks, AxisRange};
use crate::widget::data::chart::chart_common::{AxisFormat, GridStyle};
use crate::widget::data::chart::chart_render::{
    draw_x_labels, fit_column, fit_x_labels, format_axis, put_label, widest_label, y_axis_ticks,
};
use crate::widget::traits::RenderContext;

/// The value axis has about four intervals, fewer on a shorter plot
const VALUE_TICKS: usize = 4;

/// Seconds in an hour
const HOUR: u64 = 3600;

/// The value axis's labels of `values`, formatted together in `width`
/// columns (#1659)
fn value_labels(values: &[f64], width: usize, lossy: bool) -> Vec<String> {
    format_axis(&AxisFormat::Auto, values, width, lossy)
}

impl TimeSeries {
    /// The value ticks on a plot of `rows` rows, from the top row down:
    /// each tick's row in the plot (on the nice values of about four
    /// intervals, #1691, each on the row the marks of its value are on, at
    /// most one per row) and its value
    pub(super) fn value_ticks(&self, rows: u16, value: AxisRange) -> Vec<(u16, f64)> {
        y_axis_ticks(rows, VALUE_TICKS, value)
    }

    /// The width of the widest value label on a plot of `rows` rows, shown
    /// in full: the label column is widened to it, up to its cap (#1659)
    pub(super) fn value_label_columns(&self, rows: u16, value: AxisRange) -> u16 {
        let values: Vec<f64> = self
            .value_ticks(rows, value)
            .into_iter()
            .map(|(_, v)| v)
            .collect();
        widest_label(value_labels, &values)
    }

    /// A grid line on each value tick's row (`┄`, or the glyph of its
    /// `grid_style`, #1720), and the solid baseline
    /// on the plot's bottom row whether a tick lands there or not (#1705)
    pub(super) fn draw_grid(&self, ctx: &mut RenderContext, plot: &Plot) {
        let rect = plot.rect;
        if rect.height == 0 {
            return;
        }
        let span = rect.height - 1;
        let rows = self
            .value_ticks(rect.height, plot.value)
            .into_iter()
            .map(|(cell, _)| cell)
            .filter(|&cell| cell != span)
            .map(|cell| (cell, self.grid_style.map_or('┄', GridStyle::across)))
            .chain([(span, '─')]);
        for (cell, ch) in rows {
            for x in rect.x..rect.x + rect.width {
                self.put_glyph(ctx, (x, rect.y + cell), ch, self.grid_color);
            }
        }
    }

    /// Each value tick's label left of the plot, right-aligned in the
    /// `columns` columns from column `x`, formatted together and never cut
    /// (#1659)
    pub(super) fn draw_value_labels(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        (x, columns): (u16, u16),
        chrome: Color,
    ) {
        let style = Cell {
            fg: Some(chrome),
            bg: self.bg_color,
            ..Cell::default()
        };
        let ticks = self.value_ticks(plot.rect.height, plot.value);
        let values: Vec<f64> = ticks.iter().map(|&(_, v)| v).collect();
        let labels = fit_column(value_labels, &values, columns);
        for ((cell, _), label) in ticks.into_iter().zip(labels) {
            put_label(ctx, &label, (x, plot.rect.y + cell), columns, true, style);
        }
    }

    /// The format the time labels use over a time axis spanning `range`
    /// seconds: the one set, or for `Auto` the one `range` picks (see
    /// [`format_time`](Self::format_time))
    fn label_format(&self, range: u64) -> Format {
        match self.time_format {
            Format::Auto => {
                if range < 60 {
                    Format::Seconds
                } else if range < 86400 {
                    // HH:MM: the ticks fall anywhere in the hour (#1663)
                    Format::Minutes
                } else if range < 86400 * 30 {
                    Format::Days
                } else {
                    Format::Months
                }
            }
            f => f,
        }
    }

    /// The times to label along the plot, at least `gap` columns apart
    /// with both ends: about one per 12 columns, each with its column. With
    /// [`Format::Hours`] each is moved to the nearest whole hour in the
    /// range, so its label `HH:00` is its time; without a whole hour in
    /// the range they stay where they are and read `HH:MM`.
    fn time_points(&self, plot: &Plot, gap: u16) -> Vec<(u16, f64)> {
        let span = plot.rect.width.saturating_sub(1);
        let intervals = usize::from((plot.rect.width / 12).max(2)) - 1;
        let range = plot.time_range();
        let hours = (plot.time_min.div_ceil(HOUR), plot.time_max / HOUR);
        let snap = self.time_format == Format::Hours && hours.0 <= hours.1;
        let mut points: Vec<(u16, f64)> = label_ticks(intervals, span, gap)
            .into_iter()
            .map(|(i, _)| {
                let ratio = i as f64 / intervals as f64;
                let mut ts = plot.time_min + (ratio * range as f64) as u64;
                if snap {
                    let nearest = ts.saturating_add(HOUR / 2) / HOUR;
                    ts = nearest.clamp(hours.0, hours.1) * HOUR;
                }
                (plot.column(ts), ts as f64)
            })
            .collect();
        points.dedup_by(|a, b| a.1 == b.1);
        points
    }

    /// The label of time `timestamp` on an axis spanning `range` seconds
    /// in `width` columns: never rounded, its seconds then its date
    /// dropped, then a lone `…` (#1659, #1677)
    fn time_label(&self, timestamp: u64, range: u64, width: usize) -> String {
        match self.label_format(range) {
            Format::Seconds => fit_time(timestamp, width, false, true),
            Format::Minutes | Format::Hours => fit_time(timestamp, width, false, false),
            _ => fit_first([self.format_time(timestamp, range)], width),
        }
    }

    /// Time labels on row `y`, about one per 12 columns, each centered on
    /// the column of its time and moved inside the area, thinned with both
    /// ends kept when they do not fit, never cut (#1659, #1677)
    pub(super) fn draw_time_labels(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        y: u16,
        chrome: Color,
    ) {
        let range = plot.time_range();
        let labels = fit_x_labels(
            |gap| self.time_points(plot, gap),
            |values, width, _| {
                values
                    .iter()
                    .map(|&v| self.time_label(v as u64, range, width))
                    .collect()
            },
            (0, ctx.area.width),
        );
        let style = Cell {
            fg: Some(chrome),
            bg: self.bg_color,
            ..Cell::default()
        };
        draw_x_labels(ctx, &labels, y, style, None);
    }

    /// Format a timestamp (Unix seconds) for display
    ///
    /// Times and dates are in UTC: `Days` is the UTC calendar date
    /// (`MM/DD`) and `Months` the UTC year and month (`YYYY/MM`), with real
    /// month lengths and leap years. A timestamp past the calendar's range
    /// (9999-12-30 22:00:00 UTC) is printed as its Unix seconds in those
    /// two formats. `Auto` picks the format from `range`, the span of the
    /// time axis in seconds: under a minute `HH:MM:SS`, under a day
    /// `HH:MM`, under 30 days `MM/DD`, else `YYYY/MM`.
    pub fn format_time(&self, timestamp: u64, range: u64) -> String {
        let format = self.label_format(range);

        let secs = timestamp % 60;
        let mins = (timestamp / 60) % 60;
        let hours = (timestamp / 3600) % 24;
        // The UTC calendar date, or None past jiff's range
        let date = || {
            let ts = jiff::Timestamp::from_second(i64::try_from(timestamp).ok()?).ok()?;
            Some(jiff::tz::Offset::UTC.to_datetime(ts).date())
        };

        match format {
            Format::Seconds => format!("{:02}:{:02}:{:02}", hours, mins, secs),
            Format::Minutes => format!("{:02}:{:02}", hours, mins),
            Format::Hours => format!("{:02}:00", hours),
            // `Auto` was resolved to one of the formats above
            Format::Days | Format::Auto => match date() {
                Some(d) => format!("{:02}/{:02}", d.month(), d.day()),
                None => timestamp.to_string(),
            },
            Format::Months => match date() {
                Some(d) => format!("{}/{:02}", d.year(), d.month()),
                None => timestamp.to_string(),
            },
            Format::Unix => format!("{}", timestamp),
            Format::Relative => {
                let now = super::types::unix_now();
                let diff = now.saturating_sub(timestamp);
                if diff < 60 {
                    format!("{}s", diff)
                } else if diff < 3600 {
                    format!("{}m", diff / 60)
                } else if diff < 86400 {
                    format!("{}h", diff / 3600)
                } else {
                    format!("{}d", diff / 86400)
                }
            }
        }
    }
}
