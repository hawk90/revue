//! Chart value range and scale tests: bounds, non-finite points, clipping to the plot

use super::super::{count_char, render, rows};
use super::{flat, plain, plot_line_cells, sym};
use proptest::prelude::*;
use revue::style::Color;
use revue::widget::data::chart::{Axis, Marker, Series};

#[test]
fn test_chart_empty_uses_unit_bounds() {
    let buffer = render(&plain(), 40, 20);
    // X runs 0..1; Y runs 0..1 padded by 5%, its labels on the nice
    // ticks 0.0..1.0 (#1691), on the rows of their values (#990)
    // The Y labels are 4 columns ("0.00"), so the plot starts at 5; the
    // X labels are formatted together, "0.0" centered on it (#1659), on
    // the last row under a free row, "1.0" centered on the plot's last
    // column (38)
    let rows = rows(&buffer);
    assert!(rows[18].trim().is_empty(), "{:?}", rows[18]);
    assert_eq!(rows[19], "    0.0   0.2    0.4   0.6    0.8    1.0");
    assert!(rows[16].starts_with("0.00 "), "{:?}", rows[16]);
    assert!(rows[0].starts_with("1.00 "), "{:?}", rows[0]);
}

#[test]
fn test_chart_identical_values_draw_flat_line() {
    // A zero Y range is widened to +-0.5 around the value: row 8 of
    // 0..17, the row of its label 5.00
    let buffer = render(&plain().series(flat()), 40, 20);
    assert!(rows(&buffer)[8].starts_with("5.00 "));
    for x in 5..39 {
        assert_eq!(sym(&buffer, x, 8), '─', "x={x}");
    }
    assert_eq!(plot_line_cells(&buffer), 34);
}

#[test]
fn test_chart_single_point_marker_is_centered() {
    let s = Series::new("P")
        .data(vec![(5.0, 10.0)])
        .marker(Marker::Star);
    let buffer = render(&plain().series(s), 40, 20);
    assert_eq!(count_char(&buffer, '★'), 1);
    // The plot is columns 6..39: 6 + 0.5 * 32, and row 8 of 0..17, the
    // row of its label 10.00
    assert_eq!(sym(&buffer, 22, 8), '★');
    assert!(rows(&buffer)[8].starts_with("10.00 "));
    assert_eq!(plot_line_cells(&buffer), 0);
}

#[test]
fn test_chart_nan_points_are_skipped() {
    let s = Series::new("Data")
        .data(vec![
            (1.0, 2.0),
            (f64::NAN, 3.0),
            (3.0, f64::NAN),
            (4.0, 5.0),
        ])
        .marker(Marker::Star);
    let buffer = render(&plain().series(s), 40, 20);
    // Only the two finite points get markers: (1,2) -> (5,16), (4,5) -> (38,0)
    // (the Y labels are 4 columns, "2.00")
    assert_eq!(count_char(&buffer, '★'), 2);
    assert_eq!(sym(&buffer, 5, 16), '★');
    assert_eq!(sym(&buffer, 38, 0), '★');
    // ... joined by a single rising line
    assert!(rows(&buffer).iter().all(|r| !r.contains('╲')));
}

#[test]
fn test_chart_infinite_points_are_skipped() {
    let s = Series::new("Data")
        .data(vec![
            (1.0, 2.0),
            (f64::INFINITY, 3.0),
            (3.0, f64::NEG_INFINITY),
            (4.0, 5.0),
        ])
        .marker(Marker::Star);
    let buffer = render(&plain().series(s), 40, 20);
    assert_eq!(count_char(&buffer, '★'), 2);
    assert_eq!(sym(&buffer, 5, 16), '★');
    assert_eq!(sym(&buffer, 38, 0), '★');
}

#[test]
fn test_chart_points_outside_axis_bounds_are_clipped() {
    // Fixed bounds 0..10 with data reaching past both ends
    let s = Series::new("Data")
        .data(vec![(-5.0, -5.0), (5.0, 5.0), (20.0, 20.0)])
        .marker(Marker::Star);
    let chart = plain()
        .series(s)
        .x_axis(Axis::new().bounds(0.0, 10.0).grid(false))
        .y_axis(Axis::new().bounds(0.0, 10.0).grid(false));
    let buffer = render(&chart, 40, 20);
    // Only (5, 5) is inside the plot, which starts at 3 after the labels
    // "0".."10": x = 3 + 5/10*35, y = 5/10*17 down from the top
    assert_eq!(count_char(&buffer, '★'), 1);
    assert_eq!(sym(&buffer, 20, 8), '★');
    // The line through it is cut off at the plot edges, not dropped: it
    // runs from the bottom-left corner to the top-right corner
    assert_eq!(sym(&buffer, 3, 17), '╱');
    assert_eq!(sym(&buffer, 38, 0), '╱');
}

#[test]
fn test_chart_segment_crossing_the_plot_is_clipped() {
    // Both ends outside the bounds; the segment still crosses the plot
    let s = Series::new("Data").data(vec![(-10.0, 5.0), (20.0, 5.0)]);
    let chart = plain()
        .series(s)
        .x_axis(Axis::new().bounds(0.0, 10.0).grid(false))
        .y_axis(Axis::new().bounds(0.0, 10.0).grid(false));
    let buffer = render(&chart, 40, 20);
    // y = 5 on 0..10 is 8.5 rows down from the top: row 8
    let row: String = rows(&buffer)[8].chars().skip(3).collect();
    assert_eq!(row, format!("{} ", "─".repeat(36)));
}

#[test]
fn test_chart_segment_missing_the_plot_draws_nothing() {
    // Entirely above the plot, with an area fill and step series too
    let chart = plain()
        .series(Series::new("L").data(vec![(0.0, 50.0), (10.0, 60.0)]))
        .series(
            Series::new("A")
                .data(vec![(0.0, 50.0), (10.0, 60.0)])
                .area(Color::BLUE),
        )
        .series(
            Series::new("S")
                .data(vec![(0.0, 50.0), (10.0, 60.0)])
                .step(),
        )
        .x_axis(Axis::new().bounds(0.0, 10.0).grid(false))
        .y_axis(Axis::new().bounds(0.0, 10.0).grid(false));
    let buffer = render(&chart, 40, 20);
    for y in 0..18 {
        for x in 3..40 {
            assert_eq!(sym(&buffer, x, y), ' ', "({x}, {y})");
        }
    }
}

#[test]
fn test_chart_axis_bounds_override() {
    // Both bounds fixed, so no padding; the Y labels "0".."30" leave the
    // plot at 3: (5, 10) -> x = 3 + 5/20*35, y = 20/30*17 down from the
    // top, the row of its label 10
    let chart = plain()
        .series(
            Series::new("P")
                .data(vec![(5.0, 10.0)])
                .marker(Marker::Star),
        )
        .x_axis(Axis::new().bounds(0.0, 20.0).grid(false))
        .y_axis(Axis::new().bounds(0.0, 30.0).grid(false));
    let buffer = render(&chart, 40, 20);
    assert_eq!(sym(&buffer, 11, 11), '★');
    let rows = rows(&buffer);
    assert!(rows[11].starts_with("10 "), "{:?}", rows[11]);
    assert!(rows[17].starts_with(" 0 "), "{:?}", rows[17]);
    assert!(rows[0].starts_with("30 "), "{:?}", rows[0]);
    assert!(rows[19].trim_end().ends_with("20"), "{:?}", rows[19]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Any finite points with auto bounds: every point is drawn inside the
    /// plot (from the column after the Y labels' gap, rows ..h-2 for a chart
    /// without title or border), the label column is at most a third of
    /// the width (#1606), and the x bounds are the data's own, so the
    /// smallest x lands in the plot's first column and the largest in its
    /// last (the column before the free one on the right)
    #[test]
    fn test_chart_points_land_inside_the_plot(
        points in prop::collection::vec((-1e6f64..1e6, -1e6f64..1e6), 1..20),
        w in 13u16..80,
        h in 5u16..30,
    ) {
        let series = Series::new("s").data(points.clone()).scatter().marker(Marker::Star);
        let buffer = render(&plain().series(series), w, h);
        // A tick's label (on the top plot row that has one), right-aligned
        // and with no spaces in it, ends before the gap column; the plot
        // starts after the gap
        let labeled: Vec<char> = (0..h - 2)
            .map(|y| (0..w).map(|x| buffer.get(x, y).unwrap().symbol).collect::<Vec<char>>())
            .find(|row| row.iter().any(|&c| c != ' ') && row.iter().find(|&&c| c != ' ') != Some(&'★'))
            .unwrap();
        let label_start = labeled.iter().position(|&c| c != ' ').unwrap() as u16;
        let gap = label_start
            + labeled[label_start as usize..].iter().position(|&c| c == ' ' || c == '★').unwrap() as u16;
        prop_assert!(gap <= w / 3, "label column {} in {}", gap, w);
        let plot_x = gap + 1;
        let mut stars = 0;
        for y in 0..h {
            for x in 0..w {
                if buffer.get(x, y).unwrap().symbol == '★' {
                    prop_assert!(x >= plot_x && y < h - 2, "point at ({}, {}) in {}x{}", x, y, w, h);
                    stars += 1;
                }
            }
        }
        prop_assert!(stars >= 1);
        let x_spread = points.iter().any(|p| p.0 != points[0].0);
        if x_spread {
            let in_col = |x: u16| (0..h).any(|y| buffer.get(x, y).unwrap().symbol == '★');
            prop_assert!(in_col(plot_x), "nothing in the first plot column");
            prop_assert!(in_col(w - 2), "nothing in the last plot column");
        }
    }
}
