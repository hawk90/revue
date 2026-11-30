//! Axes: the grid, the value labels beside it and the time labels under
//! the plot, on the rows and columns of the shared plot scale (#990)

use super::types::TimeFormat as Format;
use super::view::Plot;
use super::TimeSeries;
use crate::render::Cell;
use crate::style::Color;
use crate::utils::{char_width, display_width};
use crate::widget::data::chart::chart_common::plot::{label_ticks, AxisRange};
use crate::widget::data::chart::chart_render::put_label;
use crate::widget::traits::RenderContext;

/// The value axis has four intervals, fewer on a shorter plot
const VALUE_TICKS: usize = 4;

impl TimeSeries {
    /// The value ticks on a plot of `rows` rows, from the top row down:
    /// each tick's row in the plot (tick `i` of four on the row the marks
    /// of its value are on, at most one per row) and its label
    pub(super) fn value_ticks(&self, rows: u16, value: AxisRange) -> Vec<(u16, String)> {
        label_ticks(VALUE_TICKS, rows.saturating_sub(1), 1)
            .into_iter()
            .map(|(i, cell)| {
                let val = value.tick_value(VALUE_TICKS - i, VALUE_TICKS);
                (cell, value_label(val))
            })
            .collect()
    }

    /// A grid line on each value tick's row, the bottom one solid
    pub(super) fn draw_grid(&self, ctx: &mut RenderContext, plot: &Plot) {
        let rect = plot.rect;
        let span = rect.height - 1;
        for (cell, _) in self.value_ticks(rect.height, plot.value) {
            let ch = if cell == span { '─' } else { '┄' };
            for x in rect.x..rect.x + rect.width {
                self.put_glyph(ctx, (x, rect.y + cell), ch, self.grid_color);
            }
        }
    }

    /// Each value tick's label left of the plot, right-aligned in the
    /// `columns` columns from column `x`; a wider label is cut with `…`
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
        for (cell, label) in self.value_ticks(plot.rect.height, plot.value) {
            put_label(ctx, &label, (x, plot.rect.y + cell), columns, true, style);
        }
    }

    /// Time labels on row `y`, about one per 12 columns, each centered on
    /// the column of its time
    pub(super) fn draw_time_labels(
        &self,
        ctx: &mut RenderContext,
        plot: &Plot,
        y: u16,
        chrome: Color,
    ) {
        let area = ctx.area;
        let time_range = plot.time_range();
        let num_labels = (plot.rect.width / 12).max(2) as usize;
        for i in 0..num_labels {
            let ratio = i as f64 / (num_labels - 1) as f64;
            let ts = plot.time_min + (ratio * time_range as f64) as u64;
            let label = self.format_time(ts, time_range);
            let x = plot.column(ts);
            let half = u16::try_from(display_width(&label) / 2).unwrap_or(u16::MAX);
            let label_x = x.saturating_sub(half);
            let mut dx: u16 = 0;
            for ch in label.chars() {
                let lx = label_x.saturating_add(dx);
                if lx >= area.width {
                    break;
                }
                let mut cell = Cell::new(ch);
                cell.fg = Some(chrome);
                cell.bg = self.bg_color;
                ctx.set(lx, y, cell);
                dx = dx.saturating_add(char_width(ch) as u16);
            }
        }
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
        let format = match self.time_format {
            Format::Auto => {
                if range < 60 {
                    Format::Seconds
                } else if range < 3600 {
                    Format::Minutes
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
        };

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

/// A value label: `k` past a thousand, one decimal past one, else two
fn value_label(val: f64) -> String {
    if val.abs() >= 1000.0 {
        format!("{:.1}k", val / 1000.0)
    } else if val.abs() >= 1.0 {
        format!("{:.1}", val)
    } else {
        format!("{:.2}", val)
    }
}
