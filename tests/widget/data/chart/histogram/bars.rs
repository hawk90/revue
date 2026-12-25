//! Histogram bar tests: placement, colors, borders and both orientations

use super::super::{count_char, render, render_rows, rows};
use super::{bar_top, sym, three_bins};
use proptest::prelude::*;
use revue::style::Color;
use revue::widget::data::chart::histogram;

#[test]
fn test_histogram_bars() {
    // 37 columns over 0..30: bars at 2..14, 14..26, 26..39; heights 18, 6, 12
    let buffer = render(&three_bins(), 40, 20);
    assert_eq!(bar_top(&buffer, 2), Some(0));
    assert_eq!(bar_top(&buffer, 13), Some(0));
    assert_eq!(bar_top(&buffer, 14), Some(12));
    assert_eq!(bar_top(&buffer, 26), Some(6));
    assert_eq!(bar_top(&buffer, 38), Some(6));
    for y in 1..18 {
        assert_eq!(sym(&buffer, 1, y), ' ', "gap y={y}");
        assert_eq!(sym(&buffer, 2, y), '█', "y={y}");
    }
    assert_eq!(count_char(&buffer, '▀'), 37);
}

#[test]
fn test_histogram_fill_color_and_alias() {
    let buffer = render(&three_bins().fill_color(Color::YELLOW), 40, 20);
    assert_eq!(buffer.get(2, 17).unwrap().fg, Some(Color::YELLOW));
    let buffer = render(&three_bins().color(Color::CYAN), 40, 20);
    assert_eq!(buffer.get(2, 17).unwrap().fg, Some(Color::CYAN));
    // Default fill
    let buffer = render(&three_bins(), 40, 20);
    assert_eq!(
        buffer.get(2, 17).unwrap().fg,
        Some(Color::rgb(97, 175, 239))
    );
}

#[test]
fn test_histogram_bar_border() {
    let buffer = render(&three_bins().bar_border(Color::WHITE), 40, 20);
    // First bar spans columns 2..14: border on its first and last column
    assert_eq!(sym(&buffer, 2, 10), '│');
    assert_eq!(sym(&buffer, 13, 10), '│');
    assert_eq!(sym(&buffer, 3, 10), '█');
    assert_eq!(buffer.get(2, 10).unwrap().fg, Some(Color::WHITE));
}

#[test]
fn test_histogram_horizontal_differs_from_vertical() {
    let v = render_rows(&three_bins().vertical(), 40, 20);
    let h = render_rows(&three_bins().horizontal(), 40, 20);
    assert_ne!(v, h);
}

#[test]
fn test_histogram_horizontal_bars() {
    // The 18 rows cover 0..30 on the cells of the bin labels, 0 on row 0
    // and 30 on row 17, so the bins' edges 10 and 20 are on rows 5 and 11
    // (#1627): the bins take rows 0..5, 5..11 and 11..18, and bars of 3, 1
    // and 2 grow right over the 36 columns from column 3 (after the
    // 2-column labels of the nice ticks 0..30) to lengths 36, 12 and 24,
    // each ending in a half block
    let buffer = render(&three_bins().horizontal(), 40, 20);
    let rows = rows(&buffer);
    let bar = |y: usize| -> String { rows[y].chars().skip(3).collect::<String>() };
    for (ys, len) in [(0..5, 36), (5..11, 12), (11..18, 24)] {
        for y in ys {
            let expected = format!("{}▌", "█".repeat(len - 1));
            assert_eq!(bar(y).trim_end(), expected, "row {y}");
        }
    }
    // No vertical bar tops
    assert_eq!(count_char(&buffer, '▀'), 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Bars stay inside the plot (right of the label column and its gap,
    /// before column w-1, rows 0..h-2 without a title) for any finite data,
    /// size and orientation; the label column is at most a third of the
    /// width.
    #[test]
    fn test_histogram_bars_stay_in_the_plot(
        data in prop::collection::vec(-1e6f64..1e6, 1..40),
        w in 15u16..80,
        h in 5u16..30,
        horizontal in any::<bool>(),
    ) {
        let hist = if horizontal { histogram(&data).horizontal() } else { histogram(&data) };
        let buffer = render(&hist, w, h);
        // The leading label glyphs of each row. Labels are right-aligned
        // (#1659), so this can measure less than the label column
        let label_end = (0..h - 2)
            .map(|y| {
                (0..w)
                    .take_while(|&x| !matches!(sym(&buffer, x, y), ' ' | '█' | '▀' | '▌'))
                    .count() as u16
            })
            .max()
            .unwrap();
        prop_assert!(label_end <= w / 3);
        for y in 0..h {
            for x in 0..w {
                if matches!(sym(&buffer, x, y), '█' | '▀' | '▌') {
                    prop_assert!((label_end + 1..w - 1).contains(&x) && y < h - 2, "bar at ({x}, {y})");
                }
            }
        }
    }
}

/// Bins spanning less than 1 fill the plot, on the columns of the bin
/// labels: 0 on the first column and the last edge on the last (#1627)
#[test]
fn test_histogram_small_range_bars_fill_the_plot() {
    use revue::widget::data::chart::{BinConfig, Histogram};
    // Bins [0, 0.2) [0.2, 0.4] holding 2 and 2: the plot is columns 2..28,
    // 0.2 on column 15
    let hist = Histogram::new(&[0.05, 0.1, 0.3, 0.35])
        .bins(BinConfig::Edges(vec![0.0, 0.2, 0.4]))
        .bar_border(Color::WHITE);
    let buffer = render(&hist, 30, 10);
    let bottom: String = (0..30).map(|x| sym(&buffer, x, 7)).collect();
    assert_eq!(
        bottom,
        format!("0 │{}││{}│ ", "█".repeat(11), "█".repeat(12))
    );
    assert_eq!(rows(&buffer)[9], "  0    0.1    0.2   0.3    0.4");

    // Horizontal: rows 0..7, 0.2 on row 3
    let buffer = render(&hist.horizontal(), 30, 10);
    let lines = rows(&buffer);
    let heads: Vec<String> = lines[..8]
        .iter()
        .map(|r| r.chars().take(4).collect())
        .collect();
    assert_eq!(
        heads,
        ["  0 ", "0.1 ", "    ", "0.2 ", "    ", "0.3 ", "    ", "0.4 "]
    );
    for y in 0..8u16 {
        let border = sym(&buffer, 4, y);
        let first_or_last = [0, 2, 3, 7].contains(&y);
        assert_eq!(
            border == '─',
            first_or_last,
            "row {y}: {:?}",
            lines[usize::from(y)]
        );
    }
}

/// `x_axis` min and max set the range shown, the bins unchanged (as
/// matplotlib's `set_xlim`): a bin outside it is not drawn, one partly
/// outside it only over its cells inside, and the labels span the range
/// (#990)
#[test]
fn test_histogram_x_axis_bounds_set_the_range_shown() {
    use revue::widget::data::chart::Axis;
    // 10..30 of the bins 0..10, 10..20, 20..30: the first bin is out, the
    // other two split the 37 columns
    let hist = three_bins().x_axis(Axis::new().bounds(10.0, 30.0).ticks(2));
    let buffer = render(&hist, 40, 20);
    let rows = rows(&buffer);
    assert_eq!(
        rows[19], " 10                20                30 ",
        "{rows:#?}"
    );
    // Bin 2 (count 1, a third of the rows) from column 2, bin 3 (count 2,
    // two thirds) from column 20 (20 on the plot's middle column) to the
    // last
    assert_eq!(bar_top(&buffer, 2), Some(12));
    assert_eq!(bar_top(&buffer, 19), Some(12));
    assert_eq!(bar_top(&buffer, 20), Some(6));
    assert_eq!(bar_top(&buffer, 38), Some(6));
    assert_eq!(sym(&buffer, 39, 17), ' ');
    // 5..25: bins 1 and 3 partly inside, bin 2 whole
    let hist = three_bins().x_axis(Axis::new().bounds(5.0, 25.0).ticks(2));
    let buffer = render(&hist, 40, 20);
    // 5..10 (count 3) on columns 2..10, 10..20 (count 1) on 11..28, 20..25
    // (count 2) on 29..38
    assert_eq!(bar_top(&buffer, 2), Some(0));
    assert_eq!(bar_top(&buffer, 10), Some(0));
    assert_eq!(bar_top(&buffer, 11), Some(12));
    assert_eq!(bar_top(&buffer, 28), Some(12));
    assert_eq!(bar_top(&buffer, 29), Some(6));
    assert_eq!(bar_top(&buffer, 38), Some(6));
    // A range past every bin draws no bar
    let none = three_bins().x_axis(Axis::new().bounds(40.0, 50.0));
    assert_eq!(count_char(&render(&none, 40, 20), '█'), 0);
    // Horizontal: the same range down the rows
    let hist = three_bins()
        .horizontal()
        .x_axis(Axis::new().bounds(10.0, 30.0).ticks(2));
    let rows = render_rows(&hist, 40, 20);
    assert!(rows[0].starts_with("10 "), "{rows:#?}");
    assert!(rows[17].starts_with("30 "), "{rows:#?}");
    assert!(
        rows.iter().all(|r| r.matches('▌').count() <= 1),
        "{rows:#?}"
    );
}

/// The histogram draws no grid by default and draws the one `grid` asks
/// for, its lines on the cells of the labels, under the bars (#990)
#[test]
fn test_histogram_grid_is_drawn_on_the_labels() {
    use revue::widget::data::chart::ChartGrid;
    let plain = render(&three_bins(), 40, 20);
    assert_eq!(count_char(&plain, '─') + count_char(&plain, '├'), 0);
    // The count labels' rows 0, 6, 12 and 17 get a line across the plot
    // (columns 2..38), under the bars: bin 1 (3) is rows 0..17 of columns
    // 2..13, bin 2 (1) rows 12..17 of 14..25 and bin 3 (2) rows 6..17
    let buffer = render(&three_bins().grid(ChartGrid::y_only()), 40, 20);
    let cells = |y: u16, xs: &[u16]| -> String { xs.iter().map(|&x| sym(&buffer, x, y)).collect() };
    assert_eq!(cells(0, &[1, 2, 14, 26, 38, 39]), " ▀─── ");
    assert_eq!(cells(6, &[1, 2, 14, 25, 26, 39]), " █──▀ ");
    assert_eq!(cells(12, &[2, 14, 26]), "█▀█");
    assert_eq!(cells(3, &[14, 26]), "  ");
    // X lines on the bin value ticks 0, 10, 20 and 30 (#1691, columns 2,
    // 14, 26 and 38), down to the bars
    let buffer = render(&three_bins().grid(ChartGrid::x_only()), 40, 20);
    let column = |x: u16| -> String { (0..18).map(|y| sym(&buffer, x, y)).collect() };
    assert_eq!(column(14), format!("{}▀{}", "│".repeat(12), "█".repeat(5)));
    assert_eq!(column(26), format!("{}▀{}", "│".repeat(6), "█".repeat(11)));
    assert_eq!(column(15), format!("{}▀{}", " ".repeat(12), "█".repeat(5)));
    assert_eq!(column(38), format!("{}▀{}", "│".repeat(6), "█".repeat(11)));
    assert_eq!(count_char(&buffer, '─'), 0);
}

/// Every bin value label sits on an X grid line: the grid is drawn on
/// every tick of the step, as Chart's, so the labels of any gap are on
/// lines (#1707). 0..130 on 23 columns steps by 10 and the labels by 50,
/// which a grid by 20 missed
#[test]
fn test_histogram_x_labels_sit_on_grid_lines() {
    use revue::widget::data::chart::{Axis, BinConfig, ChartGrid, Histogram};
    let mut data = vec![0.0; 9];
    data.push(130.0);
    let hist = Histogram::new(&data)
        .bins(BinConfig::Edges(vec![0.0, 1.3, 130.0]))
        .grid(ChartGrid::x_only())
        .x_axis(Axis::new().ticks(10));
    let rows = render_rows(&hist, 26, 12);
    let line = "█│ │ ││ │ ││ │ ││ │ │ │ ";
    assert_eq!(rows[11], "  0      50      100      ");
    assert_eq!(rows[0], format!("9 ▀{}", &line[3..]));
    for y in [1, 2, 4, 6, 7] {
        assert_eq!(rows[y], format!("  {line}"), "row {y}: {rows:#?}");
    }
    // "50" centered on column 10, "100" on 18: both grid columns
    for x in [10, 18] {
        for (y, row) in rows.iter().enumerate().take(9) {
            assert_eq!(row.chars().nth(x), Some('│'), "({x}, {y}): {rows:#?}");
        }
    }
}

/// The grid is drawn in its `GridStyle`, cell by cell, under the bars,
/// upright and on its side, at an offset and in the narrowest area it
/// draws in (#1720)
#[test]
fn test_histogram_grid_in_every_style() {
    use super::super::{assert_grid_in_every_style, GRID_COLOR};
    use revue::layout::Rect;
    use revue::widget::data::chart::ChartGrid;
    for horizontal in [false, true] {
        let chart = |style| {
            let hist = three_bins().grid(ChartGrid::both().color(GRID_COLOR).style(style));
            if horizontal {
                hist.horizontal()
            } else {
                hist
            }
        };
        for area in [Rect::new(3, 2, 40, 20), Rect::new(0, 0, 15, 8)] {
            let (across, upright) = assert_grid_in_every_style(chart, area);
            assert!(
                across > 0 && upright > 0,
                "{horizontal} {area:?}: {across} {upright}"
            );
        }
    }
}
