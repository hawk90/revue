//! TimeSeries axes tests: time formats, the grid and its color

use super::super::{render, render_rows};
use super::two_points;
use revue::style::Color;
use revue::widget::data::chart::timeseries::{TimeFormat, TimeSeries};

#[test]
fn test_time_series_time_format() {
    // Verify time_format affects format_time output
    let chart = TimeSeries::new().time_format(TimeFormat::Seconds);
    // With Seconds format, output should include colons (HH:MM:SS)
    let formatted = chart.format_time(3661, 100);
    assert_eq!(formatted, "01:01:01");
}

fn format(format: TimeFormat, timestamp: u64) -> String {
    TimeSeries::new()
        .time_format(format)
        .format_time(timestamp, 0)
}

/// Days and Months are real UTC calendar dates: month lengths, leap days
/// and year ends (#1574)
#[test]
fn test_time_series_days_and_months_are_utc_dates() {
    for (ts, day, month) in [
        (0, "01/01", "1970/01"),
        // 2023-11-14 22:13:20 UTC
        (1_700_000_000, "11/14", "2023/11"),
        // 2024-02-29, a leap day, and the next day
        (1_709_164_800, "02/29", "2024/02"),
        (1_709_251_200, "03/01", "2024/03"),
        // The last second of 2023 and the first of 2024
        (1_704_067_199, "12/31", "2023/12"),
        (1_704_067_200, "01/01", "2024/01"),
        // 2100 is not a leap year: Feb 28 is followed by Mar 1
        (4_107_456_000, "02/28", "2100/02"),
        (4_107_542_400, "03/01", "2100/03"),
    ] {
        assert_eq!(format(TimeFormat::Days, ts), day, "{ts}");
        assert_eq!(format(TimeFormat::Months, ts), month, "{ts}");
    }
}

/// The last second the calendar can show, and past it the Unix seconds
#[test]
fn test_time_series_dates_past_the_calendar_range() {
    let last = 253_402_207_200; // 9999-12-30 22:00:00 UTC
    assert_eq!(format(TimeFormat::Days, last), "12/30");
    assert_eq!(format(TimeFormat::Months, last), "9999/12");
    for ts in [last + 1, i64::MAX as u64, u64::MAX] {
        assert_eq!(format(TimeFormat::Days, ts), ts.to_string());
        assert_eq!(format(TimeFormat::Months, ts), ts.to_string());
    }
    // Clock times need no calendar: u64::MAX is 07:00:15 UTC
    assert_eq!(format(TimeFormat::Seconds, u64::MAX), "07:00:15");
}

/// Auto picks the format from the axis span: under a minute HH:MM:SS,
/// under a day HH:MM (ticks fall anywhere in the hour, so not HH:00,
/// #1663), under 30 days MM/DD, else YYYY/MM (#1574)
#[test]
fn test_time_series_auto_format_follows_the_range() {
    let chart = TimeSeries::new();
    let ts = 1_700_000_000; // 2023-11-14 22:13:20 UTC
    for (range, want) in [
        (59, "22:13:20"),
        (60, "22:13"),
        (3599, "22:13"),
        (3600, "22:13"),
        (86_399, "22:13"),
        (86_400, "11/14"),
        (86_400 * 30 - 1, "11/14"),
        (86_400 * 30, "2023/11"),
    ] {
        assert_eq!(chart.format_time(ts, range), want, "range {range}");
    }
}

#[test]
fn test_time_series_show_grid() {
    let rows = render_rows(&TimeSeries::new().series(two_points()), 40, 12);
    assert!(rows.iter().any(|r| r.contains('┄')));

    let chart = TimeSeries::new().series(two_points()).show_grid(false);
    let rows = render_rows(&chart, 40, 12);
    assert!(!rows.iter().any(|r| r.contains('┄')), "{rows:#?}");
    assert_eq!(super::super::count_char(&render(&chart, 40, 12), '●'), 2);
}

#[test]
fn test_time_series_grid_color() {
    let chart = TimeSeries::new()
        .series(two_points())
        .grid_color(Color::MAGENTA);
    let buffer = render(&chart, 40, 12);
    let grid: Vec<_> = (0..12)
        .flat_map(|y| (0..40).map(move |x| (x, y)))
        .filter_map(|(x, y)| buffer.get(x, y))
        .filter(|c| c.symbol == '┄')
        .collect();
    assert!(!grid.is_empty());
    assert!(grid.iter().all(|c| c.fg == Some(Color::MAGENTA)));
}

#[test]
fn relative_labels_count_from_the_mocked_time() {
    let (time, _clock) = super::wall_at(super::NOW);
    let chart = TimeSeries::new().time_format(TimeFormat::Relative);
    let now = super::NOW;
    assert_eq!(chart.format_time(now, 60), "0s");
    assert_eq!(chart.format_time(now - 59, 60), "59s");
    assert_eq!(chart.format_time(now - 60, 60), "1m");
    assert_eq!(chart.format_time(now - 3600, 60), "1h");
    assert_eq!(chart.format_time(now - 86_400, 60), "1d");
    assert_eq!(chart.format_time(now + 5, 60), "0s", "a point after now");
    time.advance_secs(30);
    assert_eq!(chart.format_time(now, 60), "30s");
}

#[test]
fn relative_time_labels_draw_from_the_mocked_time() {
    use revue::widget::data::chart::timeseries::{TimeRange, TimeSeriesData};
    let (_time, _clock) = super::wall_at(super::NOW);
    let chart = TimeSeries::new()
        .time_format(TimeFormat::Relative)
        .time_range(TimeRange::LastMinutes(2))
        .series(TimeSeriesData::new("cpu").point(super::NOW - 60, 5.0));
    let rows = render_rows(&chart, 40, 12);
    // Two minutes ago on the left, now on the right
    assert_eq!(rows[11], "   2m                                0s ");
    // A minute ago is the middle of the plot, on the row of its label
    assert_eq!(rows[5], "5.0 ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄●┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄ ");
}

/// The value labels' column is as wide as the widest label, at most a
/// third of the area, with a gap column before the plot (#1614); labels
/// are formatted together, right-aligned, and never cut: a shorter
/// notation when they do not fit (#1659)
#[test]
fn test_time_series_value_label_column_fits_the_widest_label() {
    let chart = |min: f64, max: f64| {
        TimeSeries::new()
            .time_range(super::fixed_range())
            .y_range(min, max)
            .bg(Color::BLUE)
    };
    // The nice ticks "1.0", "0.8", ... (#1691): 3 columns, the plot at
    // 4..19 on rows 0..7, a tick on the row of its value (#990), 0.0 on
    // the plot's bottom row
    let buffer = render(&chart(0.0, 1.0), 20, 10);
    let rows = super::super::rows(&buffer);
    let grid = "┄".repeat(15);
    let blank = " ".repeat(20);
    assert_eq!(
        rows[..9],
        [
            format!("1.0 {grid} "),
            format!("0.8 {grid} "),
            format!("0.6 {grid} "),
            blank.clone(),
            format!("0.4 {grid} "),
            format!("0.2 {grid} "),
            blank.clone(),
            format!("  0 {} ", "─".repeat(15)),
            blank,
        ]
    );
    // The labels keep the background
    for x in 0..3 {
        assert_eq!(buffer.get(x, 1).unwrap().bg, Some(Color::BLUE), "x={x}");
    }
    // "-100000" is 7 columns, past a third of 15: all in thousands, 5
    let rows = super::super::rows(&render(&chart(-123_456.0, 123_456.0), 15, 10));
    let grid = "┄".repeat(8);
    assert_eq!(rows[0], format!(" 100k {grid} "));
    assert_eq!(rows[2], format!("  50k {grid} "));
    assert_eq!(rows[3], format!("    0 {grid} "));
    assert_eq!(rows[4], format!(" -50k {grid} "));
    assert_eq!(rows[6], format!("-100k {grid} "));
    // No tick on the bottom row: the baseline is drawn there (#1705)
    assert_eq!(rows[7], format!("      {} ", "─".repeat(8)));
}

/// The plot's bottom row gets the solid baseline whenever the grid is
/// shown, with or without a tick there, and the ticks keep their dotted
/// lines; every cell of it in the grid color, from the plot's first column
/// to its last. Without the grid there is none (#1705)
#[test]
fn the_baseline_is_on_the_bottom_row_without_a_tick() {
    let chart = || {
        TimeSeries::new()
            .time_range(super::fixed_range())
            .y_range(-123_456.0, 123_456.0)
            .grid_color(Color::MAGENTA)
    };
    // 8 plot rows from column 6 to 13: ticks on rows 0, 2, 3, 4 and 6
    let buffer = render(&chart(), 15, 10);
    let rows = super::super::rows(&buffer);
    for (y, want) in [(0, '┄'), (2, '┄'), (3, '┄'), (4, '┄'), (6, '┄'), (7, '─')] {
        for x in 6..14 {
            let cell = buffer.get(x, y).unwrap();
            assert_eq!(cell.symbol, want, "({x}, {y}): {rows:#?}");
            assert_eq!(cell.fg, Some(Color::MAGENTA), "({x}, {y})");
        }
        assert_eq!(buffer.get(14, y).unwrap().symbol, ' ', "row {y}");
        assert_eq!(buffer.get(5, y).unwrap().symbol, ' ', "row {y}");
    }
    for y in [1, 5] {
        assert_eq!(rows[y], " ".repeat(15), "row {y}");
    }
    // A tick on the bottom row is drawn once, solid
    let on_tick = render_rows(&chart().y_range(0.0, 1.0), 20, 10);
    assert_eq!(on_tick[7], format!("  0 {} ", "─".repeat(15)));
    // Without the grid, no baseline and no dotted lines
    let plain = render_rows(&chart().show_grid(false), 15, 10);
    assert_eq!(plain[7], " ".repeat(15));
    assert_eq!(plain[6], format!("{:<15}", "-100k"));
}

/// Under a day, Auto shows the tick's minutes: ticks are evenly spaced, so
/// they rarely fall on the hour (#1663)
#[test]
fn auto_under_a_day_keeps_the_minutes() {
    let chart = TimeSeries::new();
    assert_eq!(chart.format_time(13 * 3600 + 45 * 60, 7200), "13:45");
    assert_eq!(chart.format_time(13 * 3600, 3600), "13:00");
    assert_eq!(chart.format_time(23 * 3600 + 59 * 60 + 59, 86_399), "23:59");
    // An explicit Hours format is still HH:00
    let hours = TimeSeries::new().time_format(TimeFormat::Hours);
    assert_eq!(hours.format_time(13 * 3600 + 45 * 60, 7200), "13:00");
}

/// The value labels belong to the axis: they stay without the grid, each
/// on the row of its value, the lowest on the plot's last row with the
/// lowest point (#990)
#[test]
fn value_labels_sit_on_their_rows_with_or_without_the_grid() {
    let chart = |grid: bool| {
        TimeSeries::new()
            .series(two_points())
            .y_range(50.0, 75.0)
            .show_legend(false)
            .show_grid(grid)
    };
    let rows = render_rows(&chart(false), 40, 12);
    // 10 plot rows: the nice ticks 50..75 by 5 (#1691) on rows 9, 7, 5,
    // 3, 1 and 0
    let labels: Vec<String> = rows.iter().map(|r| r[..2].to_string()).collect();
    assert_eq!(
        labels[..11],
        ["75", "70", "  ", "65", "  ", "60", "  ", "55", "  ", "50", "  "]
    );
    // The lowest point is on the lowest label's row, the highest on the top one's
    assert_eq!(rows[9].chars().nth(3), Some('●'), "{rows:#?}");
    assert_eq!(rows[0].chars().nth(38), Some('●'), "{rows:#?}");
    // With the grid: the same labels, the grid lines on their rows
    let grid = render_rows(&chart(true), 40, 12);
    for (y, row) in grid.iter().enumerate().take(11) {
        assert_eq!(row[..2], rows[y][..2], "row {y}");
        let line = row.chars().nth(22).unwrap();
        let want = match y {
            0 | 1 | 3 | 5 | 7 => '┄',
            9 => '─',
            _ => rows[y].chars().nth(22).unwrap(),
        };
        assert_eq!(line, want, "row {y}: {row:?}");
    }
}

/// The last time label is moved in to end at the area's edge, whole, and
/// the time labels are thinned, both ends kept, before any is cut (#1677)
#[test]
fn last_time_label_is_whole() {
    use revue::widget::data::chart::timeseries::TimeSeriesData;
    let ts = TimeSeries::new().series(TimeSeriesData::new("a").points(vec![
        (0, 0.0),
        (100, 10.0),
        (200, 5.0),
    ]));
    let rows = render_rows(&ts, 40, 12);
    assert_eq!(rows[11], " 00:00            00:01            00:03");
    // Too narrow for both ends whole: each a lone `…`, never cut
    let rows = render_rows(&ts, 10, 12);
    assert_eq!(rows[11], "   …    … ");
}

/// An explicit `Hours` format puts its ticks on whole hours, so each label
/// `HH:00` is the time of its column; without a whole hour in the range
/// the labels keep their minutes (decided for #990)
#[test]
fn hours_ticks_are_on_whole_hours() {
    use revue::widget::data::chart::timeseries::TimeSeriesData;
    let ts = |from: u64, to: u64| {
        TimeSeries::new()
            .time_format(TimeFormat::Hours)
            .series(TimeSeriesData::new("a").points(vec![(from, 0.0), (to, 10.0)]))
    };
    // 00:16..05:33: whole hours 1 to 5, the ends on 01:00 and 05:00
    let rows = render_rows(&ts(1000, 20000), 40, 12);
    assert_eq!(rows[11], "     01:00         03:00        05:00   ");
    // 01:00 is on the column of 3600 s: (3600 - 1000) / 19000 of the 34
    // plot columns from column 3
    assert_eq!(rows[11].find("01:00"), Some(3 + 4 - 2));
    // 00:16..00:33: no whole hour
    let rows = render_rows(&ts(1000, 2000), 40, 12);
    assert_eq!(rows[11], " 00:16            00:25            00:33");
}
