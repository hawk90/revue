//! ScatterChart frame tests: title, legend, grid, constructors and small areas

use super::super::{count_char, render, render_rows, rows};
use super::bare;
use revue::widget::data::chart::{
    bubble_chart, scatter_chart, Axis, ChartGrid, Legend, ScatterChart, ScatterSeries,
};

#[test]
fn test_scatter_title() {
    let chart = bare()
        .title("My Scatter")
        .series(ScatterSeries::new("D").points(&[(1.0, 1.0)]));
    let rows = render_rows(&chart, 40, 20);
    // Centered: (40 - 10) / 2 = 15
    assert_eq!(rows[0].trim_end(), format!("{}My Scatter", " ".repeat(15)));
}

#[test]
fn test_scatter_legend_lists_series() {
    let chart = ScatterChart::new()
        .grid(ChartGrid::new())
        .series(ScatterSeries::new("Series A").points(&[(1.0, 1.0), (2.0, 2.0)]))
        .series(ScatterSeries::new("Series B").points(&[(3.0, 3.0), (4.0, 4.0)]))
        .legend(Legend::top_right());
    let text = render_rows(&chart, 50, 25).join("\n");
    assert!(text.contains("■ Series A"), "{text}");
    assert!(text.contains("■ Series B"), "{text}");
}

#[test]
fn test_scatter_no_legend() {
    let chart = ScatterChart::new()
        .series(ScatterSeries::new("Series A").points(&[(1.0, 1.0)]))
        .no_legend();
    let text = render_rows(&chart, 50, 25).join("\n");
    assert!(!text.contains("Series A"));
    assert!(!text.contains('■'));
}

#[test]
fn test_scatter_legend_bottom_left() {
    // 50x25: the legend box sits one cell in from the left edge, its bottom
    // border on the row above the x labels. (Column 0 of row 22 holds the
    // first glyph of the bottom Y label, "0.95", which the box does not
    // cover.)
    let chart = ScatterChart::new()
        .grid(ChartGrid::new())
        .series(ScatterSeries::new("Series A").points(&[(1.0, 1.0), (2.0, 2.0)]))
        .legend(Legend::bottom_left());
    let rows = render_rows(&chart, 50, 25);
    let from_1 = |y: usize| -> String { rows[y].chars().skip(1).collect() };
    assert!(from_1(21).starts_with("┌──────────┐ "), "{:?}", rows[21]);
    assert!(from_1(22).starts_with("│■ Series A│ "), "{:?}", rows[22]);
    assert!(from_1(23).starts_with("└──────────┘ "), "{:?}", rows[23]);
}

#[test]
fn test_scatter_grid_y_only() {
    // Horizontal lines only: no vertical lines or tick marks
    let chart = ScatterChart::new()
        .no_legend()
        .series(ScatterSeries::new("D").points(&[(1.0, 1.0), (2.0, 2.0)]))
        .grid(ChartGrid::y_only());
    let buffer = render(&chart, 40, 20);
    assert!(count_char(&buffer, '─') > 0);
    assert_eq!(count_char(&buffer, '│'), 0);
    assert_eq!(count_char(&buffer, '┴'), 0);
}

#[test]
fn test_scatter_grid() {
    let series = || ScatterSeries::new("D").points(&[(5.0, 5.0)]);
    let with_grid = render(
        &ScatterChart::new()
            .no_legend()
            .series(series())
            .grid(ChartGrid::both()),
        40,
        20,
    );
    let without = render(&bare().series(series()), 40, 20);
    assert!(count_char(&with_grid, '│') > 0);
    assert!(count_char(&with_grid, '─') > 0);
    assert_eq!(count_char(&without, '│'), 0);
    assert_eq!(count_char(&without, '┴'), 0);
}

#[test]
fn test_scatter_helpers_match_new() {
    let series = || ScatterSeries::new("D").points(&[(1.0, 2.0), (3.0, 4.0)]);
    let base = render_rows(&ScatterChart::new().series(series()), 40, 20);
    assert_eq!(render_rows(&scatter_chart().series(series()), 40, 20), base);
    assert_eq!(render_rows(&bubble_chart().series(series()), 40, 20), base);
}

#[test]
fn test_scatter_small_area_renders_nothing() {
    let chart = ScatterChart::new().series(ScatterSeries::new("D").points(&[(1.0, 1.0)]));
    let buffer = render(&chart, 14, 20);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
    let buffer = render(&chart, 40, 7);
    assert!(rows(&buffer).iter().all(|r| r.trim().is_empty()));
}

/// Tick counts the axis takes as given: 0, and more ticks than columns
/// (#862)
#[test]
fn test_scatter_any_tick_count_draws() {
    for ticks in [0, 1, 1_000] {
        let chart = ScatterChart::new()
            .grid(ChartGrid::both())
            .x_axis(Axis::new().ticks(ticks))
            .y_axis(Axis::new().ticks(ticks))
            .series(ScatterSeries::new("s").points(&[(0.0, 0.0), (10.0, 10.0)]));
        let buffer = render(&chart, 40, 12);
        assert!(count_char(&buffer, '0') > 0, "ticks {ticks}: no labels");
    }
}

/// A 30x12 chart with horizontal grid lines and Y labels of `format` (in
/// red) on the bounds -0.25..1.25 (fixed ends are not padded, #990): the
/// nice ticks 0 and 1 (#1691), on rows 1 and 7
fn y_labeled(format: &str) -> revue::render::Buffer {
    use revue::style::Color;
    use revue::widget::data::chart::AxisFormat;
    let chart = bare()
        .grid(ChartGrid::y_only())
        .x_axis(Axis::new().ticks(1))
        .y_axis(
            Axis::new()
                .bounds(-0.25, 1.25)
                .ticks(1)
                .color(Color::RED)
                .format(AxisFormat::Custom(format.into())),
        );
    render(&chart, 30, 12)
}

/// The Y label column is as wide as the widest label, at most a third of
/// the area, and the plot starts after it and a gap column (#1614)
#[test]
fn test_scatter_y_label_column_fits_the_widest_label() {
    // "1" and "0": 1 column (#1659), the plot (its grid lines) at 2, each
    // label on its grid line's row (#1622)
    let rows = rows(&y_labeled("{}"));
    for (y, row) in rows.iter().enumerate().take(10) {
        let want = match y {
            1 => format!("1 ├{} ", "─".repeat(26)),
            7 => format!("0 ├{} ", "─".repeat(26)),
            _ => " ".repeat(30),
        };
        assert_eq!(*row, want, "row {y}");
    }
    // Labels as wide as -0.25: the column takes their width
    let rows = super::super::rows(&y_labeled("-{}.25"));
    assert_eq!(rows[1], format!("-1.25 ├{} ", "─".repeat(22)));
    assert_eq!(rows[7], format!("-0.25 ├{} ", "─".repeat(22)));
}

/// A custom label is opaque: one wider than the column is a lone `…`,
/// never part of it (#1659)
#[test]
fn test_scatter_y_labels_past_a_third_are_a_lone_ellipsis() {
    use revue::style::Color;
    // "1xxxxxxxxxx" is 11 columns, past the 10 of the column: the plot
    // at 11
    let buffer = y_labeled("{}xxxxxxxxxx");
    let lines = rows(&buffer);
    assert_eq!(lines[1], format!("         … ├{} ", "─".repeat(17)));
    assert_eq!(lines[7], format!("         … ├{} ", "─".repeat(17)));
    assert_eq!(buffer.get(9, 1).unwrap().fg, Some(Color::RED));
    assert_eq!(buffer.get(9, 7).unwrap().fg, Some(Color::RED));
    // Wide glyphs: "1가나다라다" is 11 columns
    let lines = rows(&y_labeled("{}가나다라다"));
    assert_eq!(lines[1], format!("         … ├{} ", "─".repeat(17)));
}

/// A huge tick count draws at most one grid line and Y label per row and
/// one grid line per column, on the nice step the cells have room for, the
/// X labels at least two columns apart, instead of looping once per tick
/// (#1615, #1616, #1691)
#[test]
fn test_scatter_huge_tick_counts_are_capped_at_the_cells() {
    use revue::widget::data::chart::AxisFormat;
    let chart = bare()
        .grid(ChartGrid::both())
        .x_axis(
            Axis::new()
                .ticks(usize::MAX)
                .format(AxisFormat::Custom("x".into())),
        )
        .y_axis(
            Axis::new()
                .ticks(usize::MAX)
                .format(AxisFormat::Custom("y".into())),
        );
    let rows = rows(&render(&chart, 30, 12));
    // The plot is columns 2..29 of rows 0..10 over -0.5..10.5: the step
    // 2 on the rows (a grid line and a Y label each), 0.5 on the columns
    // (a grid line each) and 1 for the X labels, on the grid lines
    let line = format!("y ├{} ", "─".repeat(26));
    let between = "  ││││││ │││││ ││││││ │││││ │ ";
    for (y, row) in rows[..9].iter().enumerate() {
        let want = if [1, 4, 7].contains(&y) {
            between
        } else {
            &line[..]
        };
        assert_eq!(*row, want, "row {y}");
    }
    assert_eq!(rows[9], "  ┴┴┴┴┴┴ ┴┴┴┴┴ ┴┴┴┴┴┴ ┴┴┴┴┴ ┴ ");
    assert_eq!(rows[10], " ".repeat(30));
    assert_eq!(rows[11], "   x x x  x x  x x x  x x x   ");
}

/// The two points (0, 0) and (10, 10) on the padded bounds -0.5..10.5,
/// with both grid lines, a red Y axis and a green X axis
fn two_points() -> ScatterChart {
    use revue::style::Color;
    use revue::widget::data::chart::Marker;
    ScatterChart::new()
        .no_legend()
        .grid(ChartGrid::both())
        .x_axis(Axis::new().color(Color::GREEN))
        .y_axis(Axis::new().color(Color::RED))
        .series(
            ScatterSeries::new("S")
                .points(&[(0.0, 0.0), (10.0, 10.0)])
                .marker(Marker::Star),
        )
}

/// Y labels sit on the rows of the horizontal grid lines and X labels are
/// centered on the vertical ones, the points on the same scale: the
/// chart area is columns 3..39 and rows 0..18 of 40x20, the ticks on the
/// nice values inside -0.5..10.5, all drawn, at an offset too (#1622,
/// #1691)
#[test]
fn test_scatter_labels_grid_and_points_share_the_chart_cells() {
    use super::super::render_at;
    use revue::layout::Rect;
    use revue::style::Color;
    // The ticks on the nice values 0..10 by 2 (#1691), each label and
    // grid line on the row or column of its value's points
    let expected: Vec<String> = [
        "10 ├────────────────────────────────★── ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        " 8 ├─────────────────────────────────── ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        " 6 ├─────────────────────────────────── ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        " 4 ├─────────────────────────────────── ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        " 2 ├─────────────────────────────────── ",
        "    │     │      │     │      │     │   ",
        "    │     │      │     │      │     │   ",
        " 0 ├★────────────────────────────────── ",
        "    ┴     ┴      ┴     ┴      ┴     ┴   ",
        "                                        ",
        "    0     2      4     6      8    10   ",
    ]
    .iter()
    .map(|r| r.to_string())
    .collect();
    assert_eq!(rows(&render(&two_points(), 40, 20)), expected);

    let buffer = render_at(&two_points(), Rect::new(3, 2, 40, 20));
    for y in 0..24u16 {
        for x in 0..45u16 {
            let cell = buffer.get(x, y).unwrap();
            let inside = (3..43).contains(&x) && (2..22).contains(&y);
            let want = if inside {
                expected[usize::from(y - 2)]
                    .chars()
                    .nth(usize::from(x - 3))
                    .unwrap()
            } else {
                ' '
            };
            assert_eq!(cell.symbol, want, "({x}, {y})");
            let label_fg = if y == 21 && cell.symbol != ' ' {
                Some(Color::GREEN)
            } else if x < 5 && cell.symbol != ' ' && inside {
                Some(Color::RED)
            } else {
                None
            };
            if label_fg.is_some() {
                assert_eq!(cell.fg, label_fg, "({x}, {y})");
            }
        }
    }
}

/// The X labels of `format` with `ticks` ticks under the points (0, 0)
/// and (10, 10) in a `width`x8 chart with vertical grid lines, and the
/// grid line row above them
fn x_labeled(format: &str, ticks: usize, width: u16) -> (String, String) {
    use revue::widget::data::chart::{AxisFormat, Marker};
    let format = match format {
        "fixed2" => AxisFormat::Fixed(2),
        custom => AxisFormat::Custom(custom.into()),
    };
    let chart = ScatterChart::new()
        .no_legend()
        .grid(ChartGrid::x_only())
        .x_axis(Axis::new().ticks(ticks).format(format))
        .series(
            ScatterSeries::new("S")
                .points(&[(0.0, 0.0), (10.0, 10.0)])
                .marker(Marker::Star),
        );
    let rows = rows(&render(&chart, width, 8));
    (rows[5].clone(), rows[7].clone())
}

/// Each X label is centered on its tick, so neighbors never overwrite
/// each other; one past the right edge is moved in, whole (#1623). Labels
/// too wide for the columns between their ticks are thinned, both ends
/// kept, and never cut (#1659)
#[test]
fn test_scatter_x_labels_are_thinned_to_fit() {
    // The nice ticks 0, 5 and 10 (#1691) on columns 3, 10 and 17: the
    // labels fit between them
    let (grid, labels) = x_labeled("fixed2", 3, 20);
    assert_eq!(grid, "   ┴      ┴      ┴  ");
    assert_eq!(labels, " 0.00   5.00   10.00");
    // Ticks 6 or 7 columns apart, 0 to 10 by 2
    let (grid, labels) = x_labeled("fixed2", 5, 40);
    assert_eq!(grid, "    ┴     ┴      ┴     ┴      ┴     ┴   ");
    assert_eq!(labels, "  0.00  2.00   4.00  6.00   8.00  10.00 ");
}

/// Labels moved in never overwrite each other; wide glyphs stay whole
/// (`rows` shows the right half of a wide glyph as '\0')
#[test]
fn test_scatter_x_labels_moved_in_never_overwrite() {
    // Ticks 0, 5 and 10 on columns 3, 13 and 23; "가10" is 4 columns
    let (grid, labels) = x_labeled("가{}", 3, 26);
    assert_eq!(grid, "   ┴         ┴         ┴  ");
    assert_eq!(labels, "  가\x000       가\x005      가\x0010 ");
}

/// A legend box drawn over the axis labels leaves out each label it would
/// cover in part, so no number is left half shown beside it (#1629)
#[test]
fn test_scatter_legend_leaves_out_the_labels_it_covers() {
    let chart = ScatterChart::new()
        .grid(ChartGrid::new())
        .series(ScatterSeries::new("Series A").points(&[(1.0, 1.0), (2.0, 2.0)]))
        .legend(Legend::bottom_left());
    let rows = render_rows(&chart, 50, 25);
    // Rows 21..23 hold the box from column 1: column 0 is empty, not the
    // first glyph of "0.95"
    for y in 21..24 {
        assert_eq!(rows[y].chars().next(), Some(' '), "row {y}: {rows:#?}");
    }
    // The labels above the box are kept
    assert!(rows[1].starts_with("2.0"), "{rows:#?}");
    // With an X title the label row is covered on the box's columns only
    let titled = ScatterChart::new()
        .grid(ChartGrid::new())
        .x_axis(revue::widget::data::chart::Axis::new().title("x"))
        .series(ScatterSeries::new("Series A").points(&[(1.0, 1.0), (2.0, 2.0)]))
        .legend(Legend::bottom_left());
    let rows = render_rows(&titled, 50, 25);
    let head: String = rows[23].chars().take(13).collect();
    assert_eq!(head, " └──────────┘", "{rows:#?}");
    // 1.0 is under the box and left out; 1.2 is past it, whole
    assert_eq!(
        rows[23], " └──────────┘1.2     1.4     1.6     1.8     2.0  ",
        "{rows:#?}"
    );
}

/// A title wider than the area is cut with `…` (#1681), on a cell
/// boundary for wide glyphs
#[test]
fn a_long_chart_title_ends_with_an_ellipsis() {
    let points = || ScatterSeries::new("s").points(&[(0.0, 0.0), (1.0, 1.0)]);
    let chart = scatter_chart()
        .title("a very long title that does not fit")
        .series(points());
    assert_eq!(render_rows(&chart, 20, 10)[0], "a very long title t…");
    // (`rows` shows the right half of a wide glyph as '\0')
    let chart = scatter_chart().title("가".repeat(20)).series(points());
    let row = &rows(&render(&chart, 20, 10))[0];
    assert_eq!(*row, format!("{}… ", "가\0".repeat(9)));
}

/// The grid is drawn in its `GridStyle`, cell by cell, both lines, at an
/// offset and in the narrowest area the chart draws in (#1720)
#[test]
fn test_scatter_grid_in_every_style() {
    use super::super::{assert_grid_in_every_style, GRID_COLOR};
    use revue::layout::Rect;
    let chart = |style| {
        ScatterChart::new()
            .no_legend()
            .series(ScatterSeries::new("D").points(&[(0.0, 0.0), (5.0, 5.0), (10.0, 10.0)]))
            .grid(ChartGrid::both().color(GRID_COLOR).style(style))
    };
    for area in [Rect::new(3, 2, 40, 20), Rect::new(0, 0, 15, 8)] {
        let (across, upright) = assert_grid_in_every_style(chart, area);
        assert!(across > 0 && upright > 0, "{area:?}: {across} {upright}");
    }
}
