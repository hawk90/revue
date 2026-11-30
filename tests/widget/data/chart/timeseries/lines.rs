//! TimeSeries series tests: points, solid and step lines, fills and several series

use super::super::{render, render_rows};
use proptest::prelude::*;
use revue::style::Color;
use revue::widget::data::chart::timeseries::{TimeLineStyle, TimeSeries, TimeSeriesData};

#[test]
fn test_time_series_render() {
    let chart = TimeSeries::new().title("Test").series(
        TimeSeriesData::new("Data")
            .point(1000, 50.0)
            .point(2000, 75.0),
    );
    let rows = render_rows(&chart, 60, 20);
    assert_eq!(rows[0].trim(), "Test");
    assert_eq!(rows[1].trim(), "─ Data");
    // The two points, joined by a line
    assert_eq!(super::super::count_char(&render(&chart, 60, 20), '●'), 2);
    assert!(rows[2..18].iter().any(|r| r.contains("──")), "{rows:#?}");
}

#[test]
fn test_time_series_render_multiple_series() {
    let chart = TimeSeries::new()
        .series(TimeSeriesData::new("Series1").point(1000, 50.0))
        .series(
            TimeSeriesData::new("Series2")
                .point(1000, 75.0)
                .color(Color::RED),
        );
    let buffer = render(&chart, 60, 20);
    assert_eq!(
        super::super::rows(&buffer)[0].trim(),
        "─ Series1   ─ Series2"
    );
    let points: Vec<_> = (0..20)
        .flat_map(|y| (0..60).map(move |x| (x, y)))
        .filter_map(|(x, y)| buffer.get(x, y))
        .filter(|c| c.symbol == '●')
        .map(|c| c.fg)
        .collect();
    assert_eq!(points, [Some(Color::RED), Some(Color::CYAN)]);
}

#[test]
fn test_time_series_render_step_line() {
    let chart = TimeSeries::new().series(
        TimeSeriesData::new("Data")
            .line_style(TimeLineStyle::Step)
            .point(1000, 50.0)
            .point(2000, 75.0),
    );
    let rows = render_rows(&chart, 40, 12);
    assert_eq!(rows[0].trim(), "┐ Data");
    // Flat at the first value, then straight up at the second timestamp
    assert!(rows[8].contains("●────"), "{rows:#?}");
    let riser: String = rows[2..9]
        .iter()
        .map(|r| r.chars().nth(38).unwrap())
        .collect();
    assert_eq!(riser, "│││││││");
}

#[test]
fn test_time_series_render_filled() {
    let chart = TimeSeries::new().series(
        TimeSeriesData::new("Data")
            .filled()
            .point(1000, 50.0)
            .point(2000, 75.0),
    );
    let buffer = render(&chart, 40, 12);
    // The area under the line takes a dark shade of the series color
    let shade = Some(Color::rgb(0, 76, 76));
    assert_eq!(buffer.get(37, 9).unwrap().bg, shade);
    assert_eq!(buffer.get(9, 9).unwrap().bg, shade);
    assert_eq!(buffer.get(9, 2).unwrap().bg, None);
}

/// A plot row by row: the glyph of each cell, or `#` for a blank cell with
/// the fill shade and `?` for any other background; a glyph keeps the fill
/// shade under it (#1673)
fn fill_rows(buffer: &revue::render::Buffer, shade: Color) -> Vec<String> {
    (0..buffer.height())
        .map(|y| {
            (0..buffer.width())
                .map(|x| {
                    let c = buffer.get(x, y).unwrap();
                    match (c.symbol, c.bg) {
                        (_, None) => c.symbol,
                        (' ', Some(bg)) if bg == shade => '#',
                        (_, Some(bg)) if bg == shade => c.symbol,
                        _ => '?',
                    }
                })
                .collect()
        })
        .collect()
}

fn filled_chart(points: Vec<(u64, f64)>, style: TimeLineStyle, filled: bool) -> TimeSeries {
    let data = TimeSeriesData::new("Data").points(points).line_style(style);
    TimeSeries::new()
        .series(if filled { data.filled() } else { data })
        .show_grid(false)
        .show_legend(false)
}

/// The fill goes under the line: the line and the points are drawn over it
/// (#996)
#[test]
fn test_time_series_filled_keeps_its_line() {
    let chart = filled_chart(vec![(1000, 50.0), (2000, 75.0)], TimeLineStyle::Solid, true);
    let buffer = render(&chart, 36, 8);
    let shade = Color::rgb(0, 76, 76);
    assert_eq!(
        fill_rows(&buffer, shade)[..6],
        [
            "                               ───● ",
            "70                     ────────#### ",
            "60             ────────############ ",
            "       ────────#################### ",
            "50 ●───############################ ",
            "   ################################ ",
        ]
    );
    // The line keeps the series color
    assert_eq!(buffer.get(31, 0).unwrap().fg, Some(Color::CYAN));
    assert_eq!(buffer.get(34, 0).unwrap().fg, Some(Color::CYAN));
}

/// A step's fill follows the step: flat under the first value, rising at
/// the next timestamp
#[test]
fn test_time_series_filled_step_follows_the_step() {
    let points = vec![(1000, 50.0), (1500, 90.0), (2000, 10.0)];
    let buffer = render(&filled_chart(points, TimeLineStyle::Step, true), 40, 12);
    assert_eq!(
        fill_rows(&buffer, Color::rgb(0, 76, 76))[..10],
        [
            "                    ●─────────────────│ ",
            "80                  │#################│ ",
            "                    │#################│ ",
            "60                  │#################│ ",
            "   ●────────────────│#################│ ",
            "40 ###################################│ ",
            "   ###################################│ ",
            "20 ###################################│ ",
            "   ###################################● ",
            "   #################################### ",
        ]
    );
}

/// For each line style, area and data: the glyphs are the same with and
/// without the fill, no fill is above the line, and every cell below the
/// line down to the bottom row of the plot is filled
#[test]
fn test_time_series_fill_stays_under_the_line() {
    let data = [
        vec![(1000, 50.0), (2000, 75.0)],
        vec![(1000, 50.0), (1500, 90.0), (2000, 10.0)],
        vec![(0, 0.0), (10, 100.0), (11, 0.0), (40, 60.0)],
    ];
    let styles = [
        TimeLineStyle::Solid,
        TimeLineStyle::Step,
        TimeLineStyle::Dashed,
        TimeLineStyle::Dotted,
    ];
    for points in &data {
        for style in styles {
            for (w, h) in [(40, 12), (10, 5), (13, 30)] {
                let plain = render(&filled_chart(points.clone(), style, false), w, h);
                let filled = render(&filled_chart(points.clone(), style, true), w, h);
                let case = format!("{points:?} {style:?} {w}x{h}");
                assert_eq!(
                    super::super::rows(&filled),
                    super::super::rows(&plain),
                    "{case}"
                );
                // The plot is rows 0..h-2. Dashed and dotted lines leave
                // gaps, which the fill shows through, so the columns are
                // checked for solid and step lines.
                if !matches!(style, TimeLineStyle::Solid | TimeLineStyle::Step) {
                    continue;
                }
                // The plot starts past a value label (on the first row
                // that has one) and the gap column after it
                let label_row = (0..h - 2)
                    .find(|&y| {
                        let first = (0..w)
                            .map(|x| filled.get(x, y).unwrap().symbol)
                            .find(|&c| c != ' ');
                        first.is_some_and(|c| c.is_ascii_digit() || c == '-')
                    })
                    .unwrap();
                let sym = |x: u16| filled.get(x, label_row).unwrap().symbol;
                let label_start = (0..w).find(|&x| sym(x) != ' ').unwrap();
                let plot_x = (label_start..w).find(|&x| sym(x) == ' ').unwrap() + 1;
                for x in plot_x..w {
                    let column: Vec<_> = (0..h - 2).map(|y| filled.get(x, y).unwrap()).collect();
                    let top = column
                        .iter()
                        .position(|c| c.symbol != ' ')
                        .unwrap_or(column.len());
                    assert!(column[..top].iter().all(|c| c.bg.is_none()), "{case} x={x}");
                    for (y, c) in column.iter().enumerate().skip(top) {
                        assert!(
                            c.symbol != ' ' || c.bg.is_some(),
                            "{case} gap at ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Every point lands in the plot: right of the value labels and their
    /// gap column (the labels at most a third of the width), below the
    /// legend row and above the time labels.
    #[test]
    fn test_time_series_points_stay_in_the_plot(
        points in prop::collection::vec((0u64..1_000_000, -1e6f64..1e6), 1..30),
        w in 15u16..80,
        h in 7u16..30,
    ) {
        let chart = TimeSeries::new().series(TimeSeriesData::new("s").points(points));
        let buffer = render(&chart, w, h);
        // A labeled row (under the legend) starts with the right-aligned
        // value label, which holds no spaces, then the gap column; the
        // plot starts after it
        let label_row = (1..h - 2)
            .find(|&y| {
                let first = (0..w).map(|x| buffer.get(x, y).unwrap().symbol).find(|&c| c != ' ');
                first.is_some_and(|c| c.is_ascii_digit() || c == '-' || c == '…')
            })
            .unwrap();
        let sym = |x: u16| buffer.get(x, label_row).unwrap().symbol;
        let label_start = (0..w).find(|&x| sym(x) != ' ').unwrap();
        let label_end = (label_start..w).find(|&x| sym(x) == ' ').unwrap();
        prop_assert!(label_end <= w / 3);
        let plot_x = label_end + 1;
        for y in 0..h {
            for x in 0..w {
                if buffer.get(x, y).unwrap().symbol == '●' {
                    prop_assert!((plot_x..w - 1).contains(&x) && (1..h - 2).contains(&y), "point at ({x}, {y})");
                }
            }
        }
    }
}

/// Every fill goes under every line: a later filled series does not cover
/// an earlier series' line (#1674)
#[test]
fn fills_are_drawn_under_every_line() {
    let chart = TimeSeries::new()
        .series(
            TimeSeriesData::new("a")
                .points(vec![(0, 1.0), (100, 1.0)])
                .color(Color::RED),
        )
        .series(
            TimeSeriesData::new("b")
                .points(vec![(0, 10.0), (100, 10.0)])
                .color(Color::BLUE)
                .filled(),
        )
        .show_grid(false)
        .show_legend(false);
    let buffer = render(&chart, 40, 12);
    let shade = Some(Color::rgb(0, 0, 76));
    // The red line on row 8, columns 3..=38 (after the value labels of
    // the nice ticks, "10" the widest), over the fill
    for x in 3..39 {
        let cell = buffer.get(x, 8).unwrap();
        let want = if x == 3 || x == 38 { '●' } else { '─' };
        assert_eq!((cell.symbol, cell.fg), (want, Some(Color::RED)), "x={x}");
        assert_eq!(cell.bg, shade, "x={x}");
    }
    // The blue line on the top row, the fill under it down to the plot's
    // last row, past the red line
    for x in 3..39 {
        assert_eq!(buffer.get(x, 0).unwrap().fg, Some(Color::BLUE), "x={x}");
        for y in (1..8).chain([9]) {
            let cell = buffer.get(x, y).unwrap();
            assert_eq!((cell.symbol, cell.bg), (' ', shade), "({x}, {y})");
        }
    }
}

/// A NaN or infinite value draws no point and the line joins the points
/// around it
#[test]
fn values_that_are_not_finite_draw_no_point() {
    let with = |value: f64| {
        TimeSeries::new()
            .series(TimeSeriesData::new("s").points(vec![(0, 0.0), (50, value), (100, 10.0)]))
            .show_grid(false)
            .show_legend(false)
    };
    let without = TimeSeries::new()
        .series(TimeSeriesData::new("s").points(vec![(0, 0.0), (100, 10.0)]))
        .show_grid(false)
        .show_legend(false);
    let want = render_rows(&without, 40, 12);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(render_rows(&with(value), 40, 12), want, "{value}");
    }
}

/// Every point goes over every line: a later series' line does not cover
/// an earlier series' point (#1674)
#[test]
fn points_are_drawn_over_every_line() {
    let chart = TimeSeries::new()
        .series(
            TimeSeriesData::new("a")
                .points(vec![(0, 0.0), (50, 5.0), (100, 10.0)])
                .color(Color::RED),
        )
        .series(
            TimeSeriesData::new("b")
                .points(vec![(0, 5.0), (100, 5.0)])
                .color(Color::BLUE),
        )
        .show_grid(false)
        .show_legend(false);
    let buffer = render(&chart, 40, 12);
    let points = |color: Color| -> Vec<(u16, u16)> {
        (0..12)
            .flat_map(|y| (0..40).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let cell = buffer.get(x, y).unwrap();
                cell.symbol == '●' && cell.fg == Some(color)
            })
            .collect()
    };
    // The red middle point lies on the blue line
    assert_eq!(points(Color::RED), [(38, 0), (20, 4), (3, 8)]);
    assert_eq!(points(Color::BLUE), [(3, 4), (38, 4)]);
    let blue_line = buffer.get(21, 4).unwrap();
    assert_eq!((blue_line.symbol, blue_line.fg), ('─', Some(Color::BLUE)));
}
