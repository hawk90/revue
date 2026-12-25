//! Chart axis tests: tick labels, label formats, grid lines and axis titles

use super::super::{count_char, render, render_rows, rows};
use super::{diagonal, plain, sym};
use revue::layout::Rect;
use revue::widget::data::chart::{Axis, AxisFormat, Chart, Series};

#[test]
fn test_chart_negative_values_labels() {
    let s = Series::new("D").data(vec![(-5.0, -3.0), (-2.0, -1.0), (0.0, 0.0)]);
    let rows = render_rows(&plain().series(s), 40, 20);
    // Y -3..0 padded to -3.15..0.15, labeled on the nice ticks -3.00..0.00
    // (#1691) on the rows of their marks: a 5-column label column, the
    // plot at 6
    assert!(rows[16].starts_with("-3.00 ╱"), "{:?}", rows[16]);
    assert!(rows[0].starts_with(" 0.00 "), "{:?}", rows[0]);
    // X labels are centered on their tick: "-5" starts one column left of the plot
    assert!(rows[19][5..].starts_with("-5"), "{:?}", rows[19]);
}

/// The default format shows each axis's numbers in full when they fit,
/// formatted together, so `500` never sits next to `1.0e3` (#990, #1659)
#[test]
fn test_chart_large_values_are_shown_in_full() {
    let s = Series::new("D").data(vec![(1000.0, 2000.0), (3000.0, 4000.0)]);
    let auto = plain().y_axis(Axis::new().grid(false));
    let rows = render_rows(&auto.series(s), 40, 20);
    // The nice ticks: 500 apart on Y, 500 apart on X (#1691)
    for (y, label) in [
        (0, "4000 "),
        (4, "3500 "),
        (8, "3000 "),
        (12, "2500 "),
        (16, "2000 "),
    ] {
        assert!(rows[y].starts_with(label), "{:?}", rows[y]);
    }
    assert_eq!(rows[19], "   1000    1500    2000    2500     3000");
}

#[test]
fn test_chart_small_values_are_shown_in_full() {
    let s = Series::new("D").data(vec![(0.001, 0.002), (0.003, 0.004)]);
    let auto = plain().y_axis(Axis::new().grid(false));
    let rows = render_rows(&auto.series(s), 40, 20);
    // One decimal count for the whole axis, on the nice ticks (#1691)
    assert!(rows[16].starts_with("0.0020 "), "{:?}", rows[16]);
    assert!(rows[0].starts_with("0.0040 "), "{:?}", rows[0]);
    assert_eq!(rows[19], "    0.0010 0.0015  0.0020  0.0025 0.0030");
}

#[test]
fn test_chart_axis_formats() {
    let s = Series::new("D").data(vec![(0.0, 0.0), (1.0, 1.0)]);
    let chart = plain()
        .series(s)
        .x_axis(
            Axis::new()
                .bounds(0.0, 1.0)
                .grid(false)
                .format(AxisFormat::Percent),
        )
        .y_axis(
            Axis::new()
                .bounds(0.0, 1.0)
                .grid(false)
                .format(AxisFormat::Custom("v{}".to_string())),
        );
    let rows = render_rows(&chart, 40, 20);
    // "v0.2" is the widest Y label: the plot starts at 5
    assert!(rows[17].starts_with("  v0 "), "{:?}", rows[17]);
    assert!(rows[0].starts_with("  v1 "), "{:?}", rows[0]);
    assert!(rows[19][4..].starts_with("0%"), "{:?}", rows[19]);
    // "100%" is centered on the plot's last column, which leaves it the
    // frame's free column on the right to end in (#990)
    assert_eq!(rows[19], "    0%    20%    40%   60%    80%   100%");

    let fixed = plain()
        .series(Series::new("D").data(vec![(0.0, 0.0), (1.0, 1.0)]))
        .y_axis(
            Axis::new()
                .bounds(0.0, 1.0)
                .grid(false)
                .format(AxisFormat::Fixed(3)),
        );
    let rows = render_rows(&fixed, 40, 20);
    assert!(rows[17].starts_with("0.000 "), "{:?}", rows[17]);

    let integer = plain()
        .series(Series::new("D").data(vec![(0.0, 0.0), (1.0, 1.0)]))
        .y_axis(
            Axis::new()
                .bounds(0.0, 5.67)
                .grid(false)
                .format(AxisFormat::Integer),
        );
    let rows = render_rows(&integer, 40, 20);
    // One-column labels "0".."5", the nice ticks inside 0..5.67 (#1691)
    assert!(rows[2].starts_with("5 "), "{:?}", rows[2]);
    assert!(rows[17].starts_with("0 "), "{:?}", rows[17]);
    assert!(rows[0].trim().is_empty(), "{:?}", rows[0]);
}

#[test]
fn test_chart_grid_lines() {
    let chart = Chart::new().no_legend().series(diagonal());
    let buffer = render(&chart, 40, 20);
    // Default axes draw grid lines both ways, `plain` none
    assert!(count_char(&buffer, '┄') > 0);
    assert!(count_char(&buffer, '┊') > 0);

    let buffer = render(&plain().series(diagonal()), 40, 20);
    assert_eq!(count_char(&buffer, '┄'), 0);
    assert_eq!(count_char(&buffer, '┊'), 0);
}

#[test]
fn test_chart_axis_titles() {
    let chart = plain()
        .x_axis(Axis::new().title("X Axis").grid(false))
        .y_axis(Axis::new().title("Y Axis").grid(false))
        .series(Series::new("Test").data(vec![(1.0, 2.0)]));
    let buffer = render(&chart, 40, 20);
    let rows = rows(&buffer);
    // X title centered under the plot on row 19, the X labels on row 18
    // and a free row between them and the plot (rows 0..17)
    assert_eq!(rows[19].trim(), "X Axis");
    assert!(rows[17].trim().is_empty(), "{:?}", rows[17]);
    // Y title written vertically in column 0, centered on the plot height
    let column: String = (5..11).map(|y| sym(&buffer, 0, y)).collect();
    assert_eq!(column, "Y Axis");
}

/// `ticks(0)` labels the axis once, not with NaN (#862)
#[test]
fn test_chart_zero_ticks_draws_no_nan() {
    let chart = Chart::new()
        .series(Series::new("s").data(vec![(0.0, 0.0), (10.0, 10.0)]))
        .x_axis(Axis::new().ticks(0))
        .y_axis(Axis::new().ticks(0));
    let text = render_rows(&chart, 40, 12).join("\n");
    assert!(!text.contains("NaN"), "{text}");
}

/// Y labels of 65536 columns are right-aligned by their real width, so
/// they start at the label column's left edge instead of at its last
/// column, and the X title of 65536 columns starts at the plot's left
/// edge instead of its middle; inside an area at an offset (#1596)
#[test]
fn test_chart_y_labels_and_x_title_wider_than_u16() {
    use super::super::render_at;
    let chart = plain()
        .y_axis(
            Axis::new()
                .grid(false)
                .format(AxisFormat::Custom("y".repeat(65_536))),
        )
        .x_axis(Axis::new().grid(false).title("t".repeat(65_536)));
    let rows = rows(&render_at(&chart, Rect::new(3, 2, 30, 12)));
    // The area is columns 3..33, rows 2..14; ticks on plot rows 0, 1, 3,
    // 4, 6 and 7 (the nice ticks 1.0 down to 0.0, #1691). Each label is
    // wider than the label column, a third of the area (#1606), so it is a
    // lone `…` at its right end: a custom label is opaque (#1659). The
    // plot is blank after it; then a free row, the X labels and the X title
    assert!(rows[11].trim().is_empty(), "{rows:#?}");
    for y in [2, 3, 5, 6, 8, 9] {
        assert_eq!(
            rows[y],
            format!("{}…{}", " ".repeat(12), " ".repeat(22)),
            "row {y}"
        );
    }
    // The X title over the plot's columns (area column 11 on, the
    // frame's free column after them), cut with `…` (#1681)
    assert_eq!(
        rows[13],
        format!("{}{}…   ", " ".repeat(14), "t".repeat(17))
    );
    assert!(rows[14].trim().is_empty() && rows[1].trim().is_empty());
}

/// X labels of 65536 columns are centered by their real width, so the
/// first one starts at the area's left edge instead of at its tick, and a
/// Y title of 65536 chars runs down the whole first column instead of
/// starting halfway and wrapping its row; inside an area at an offset
/// (#1596)
#[test]
fn test_chart_x_labels_and_y_title_wider_than_u16() {
    use super::super::render_at;
    let chart = plain()
        .x_axis(
            Axis::new()
                .grid(false)
                .format(AxisFormat::Custom("q".repeat(65_536))),
        )
        .y_axis(Axis::new().grid(false).title("v".repeat(65_536)));
    let buffer = render_at(&chart, Rect::new(3, 2, 30, 12));
    let rows = rows(&buffer);
    // The title runs down to the frame's last row, cut with `…` there
    // (#1692)
    let column: String = (0..16).map(|y| sym(&buffer, 3, y)).collect();
    assert_eq!(column, format!("  {}…  ", "v".repeat(11)));
    // The X label row (area row 11, under a free row): the title in
    // column 0, then, past the Y label column (#1708), the labels. They
    // are wider than any slot, thinned to both ends (the last on the
    // plot's last column, the frame's free column after it) and each a
    // lone `…`: a custom label is opaque and never cut (#1659)
    assert_eq!(rows[12].trim(), "v", "{:?}", rows[12]);
    assert_eq!(
        rows[13], "   …    …                      …   ",
        "{:?}",
        rows[13]
    );
}

// #1606: the Y label column fits the widest Y label, up to a third of the
// area; X labels too wide for their slots are never cut

/// A 30x12 chart whose two Y labels are `format` of 0 and 1 (in red), with
/// X labels "0" and "1" on row 11, under a free row: "0" marks the plot's
/// first column
fn y_labels(format: &str) -> revue::render::Buffer {
    use revue::style::Color;
    let chart = plain()
        .x_axis(Axis::new().bounds(0.0, 1.0).ticks(1).grid(false))
        .y_axis(
            Axis::new()
                .bounds(0.0, 1.0)
                .ticks(1)
                .grid(false)
                .color(Color::RED)
                .format(AxisFormat::Custom(format.to_string())),
        );
    render(&chart, 30, 12)
}

/// Row `y` of `buffer` from column `from` to `to` (exclusive)
fn cells(buffer: &revue::render::Buffer, y: u16, from: u16, to: u16) -> String {
    (from..to).map(|x| sym(buffer, x, y)).collect()
}

#[test]
fn test_chart_y_label_column_is_as_wide_as_the_widest_label() {
    // One column: the plot starts after it and the gap, at 2
    let b = y_labels("{}");
    assert_eq!(cells(&b, 9, 0, 3), "0  ");
    assert_eq!(cells(&b, 0, 0, 3), "1  ");
    assert_eq!(cells(&b, 11, 0, 4), "  0 ");
    // Nine columns, one under the cap of 30 / 3
    let b = y_labels("{}xxxxxxxx");
    assert_eq!(cells(&b, 9, 0, 11), "0xxxxxxxx  ");
    assert_eq!(cells(&b, 0, 0, 11), "1xxxxxxxx  ");
    assert_eq!(cells(&b, 11, 9, 12), " 0 ");
    // Ten columns, exactly the cap: not cut
    let b = y_labels("{}xxxxxxxxx");
    assert_eq!(cells(&b, 9, 0, 12), "0xxxxxxxxx  ");
    assert_eq!(cells(&b, 11, 10, 13), " 0 ");
    // The X labels stay at the plot's ends, the last column left free
    assert_eq!(sym(&b, 28, 11), '1');
    assert_eq!(sym(&b, 29, 11), ' ');
}

/// A custom label is opaque: one wider than the column is a lone `…`,
/// never part of it (#1659)
#[test]
fn test_chart_y_labels_past_the_cap_are_a_lone_ellipsis() {
    use revue::style::Color;
    // Eleven columns, past the ten of the column: `…` at its right end,
    // the plot still at 11 and nothing drawn over it
    let b = y_labels("{}xxxxxxxxxx");
    assert_eq!(cells(&b, 9, 0, 12), "         …  ");
    assert_eq!(cells(&b, 0, 0, 12), "         …  ");
    assert_eq!(cells(&b, 11, 10, 13), " 0 ");
    for y in [0, 9] {
        assert_eq!(b.get(9, y).unwrap().fg, Some(Color::RED), "row {y}");
        assert!(cells(&b, y, 10, 30).trim().is_empty(), "row {y}");
    }
    // Wide glyphs: "0가나다라마" is 11 columns
    let b = y_labels("{}가나다라마");
    assert_eq!(cells(&b, 9, 0, 12), "         …  ");
    assert_eq!(cells(&b, 11, 10, 13), " 0 ");
}

#[test]
fn test_chart_long_x_labels_are_never_cut() {
    // Ticks 0, 5 and 10 on plot columns 6, 22 and 38 (the empty chart's
    // Y labels are 5 columns, column 39 is the frame's free column). The
    // labels (27 and 28 columns) do not fit between the ticks: thinned to
    // both ends, which still do not both fit, so the one that does not is
    // a lone `…` (#1659, #1631)
    let chart = plain().x_axis(
        Axis::new()
            .bounds(0.0, 10.0)
            .ticks(2)
            .grid(false)
            .format(AxisFormat::Custom("{}abcdefghijklmnopqrstuvwxyz".into())),
    );
    let rows = render_rows(&chart, 40, 20);
    assert_eq!(
        rows[19], "0abcdefghijklmnopqrstuvwxyz           … ",
        "{:?}",
        rows[19]
    );
}

/// The label column is a third of the area at most, so a 10x5 chart (one
/// of 3 columns and the gap) has room for its 7-column plot, a free row
/// and a free column; a 10x4 one has no room for 3 plot rows
#[test]
fn test_chart_a_narrow_label_column_leaves_room_for_the_plot() {
    let chart = plain()
        .x_axis(Axis::new().bounds(0.0, 1.0).ticks(1).grid(false))
        .y_axis(Axis::new().bounds(0.0, 1.0).ticks(1).grid(false));
    let rows = render_rows(&chart, 10, 5);
    assert_eq!(rows[0], "1         ");
    assert_eq!(rows[2], "0         ");
    assert_eq!(rows[3], "          ");
    assert_eq!(rows[4], "  0     1 ");
    assert!(render_rows(&chart, 10, 4)
        .iter()
        .all(|r| r.trim().is_empty()));
}

// #1615: one label per row (Y) and per two columns (X), both ends kept;
// #1616: a huge tick count costs no more than the cells

#[test]
fn test_chart_y_labels_on_the_same_row_draw_one() {
    use revue::style::Color;
    // Ten ticks over 0..10 on a 4-row plot: the nice step 1 is closer
    // than a row, so the step is 5 (#1691), 10 on row 0, 5 on row 1 (the
    // row its marks are on, 1.5 rows down) and 0 on row 3; right-aligned
    // in the 2-column label column; then a free row and the X labels, the
    // last column left free
    let chart = plain()
        .x_axis(Axis::new().bounds(0.0, 1.0).ticks(1).grid(false))
        .y_axis(
            Axis::new()
                .bounds(0.0, 10.0)
                .ticks(10)
                .grid(false)
                .color(Color::RED),
        );
    let buffer = render(&chart, 30, 6);
    let rows = rows(&buffer);
    let blank = " ".repeat(27);
    assert_eq!(rows[0], format!("10 {blank}"));
    assert_eq!(rows[1], format!(" 5 {blank}"));
    assert_eq!(rows[2], " ".repeat(30));
    assert_eq!(rows[3], format!(" 0 {blank}"));
    assert_eq!(rows[4], " ".repeat(30));
    assert_eq!(rows[5], format!("   0{}1 ", " ".repeat(24)));
    for (x, y) in [(0, 0), (1, 0), (1, 1), (1, 3)] {
        assert_eq!(buffer.get(x, y).unwrap().fg, Some(Color::RED), "({x}, {y})");
    }
}

/// A 30x8 chart whose X axis has `ticks` ticks labeled "x" and whose Y
/// axis has `ticks` ticks labeled "y", in an area at an offset
fn crowded(ticks: usize, grid: bool) -> Vec<String> {
    use super::super::render_at;
    let chart = plain()
        .x_axis(
            Axis::new()
                .ticks(ticks)
                .grid(grid)
                .format(AxisFormat::Custom("x".into())),
        )
        .y_axis(
            Axis::new()
                .ticks(ticks)
                .grid(grid)
                .format(AxisFormat::Custom("y".into())),
        );
    let rows = rows(&render_at(&chart, Rect::new(3, 2, 30, 8)));
    rows[2..10]
        .iter()
        .map(|r| r.chars().skip(3).take(30).collect())
        .collect()
}

#[test]
fn test_chart_x_labels_closer_than_two_columns_draw_every_other() {
    // 100 ticks on the 27 plot columns from column 2 (0..1, 26 columns
    // apart at the ends): the nice step 0.01 grows to 0.1, the first at
    // least two columns apart (#1691), on columns 2 + 26 * i / 10, the
    // last column left free; the X labels under a free row
    let rows = crowded(100, false);
    assert_eq!(rows[7], "  x x  x x  x  x x  x x  x  x ");
    assert_eq!(rows[6], " ".repeat(30));
    // On the 6 rows of -0.05..1.05 the step is 0.5: 1.0, 0.5 and 0.0 on
    // rows 0, 2 and 4
    let label = format!("y{}", " ".repeat(29));
    let blank = " ".repeat(30);
    assert_eq!(
        rows[..6],
        [&label[..], &blank, &label, &blank, &label, &blank]
    );
}

#[test]
fn test_chart_huge_tick_counts_are_capped_at_the_cells() {
    // usize::MAX ticks: the same labels as for 100, drawn without one
    // loop per tick, with a grid line on every tick of the step
    let rows = crowded(usize::MAX, false);
    assert_eq!(rows, crowded(100, false));
    let rows = crowded(usize::MAX, true);
    assert_eq!(rows[7], "  x x  x x  x  x x  x x  x  x ");
    for y in [0, 2, 4] {
        assert!(rows[y].starts_with("y "), "row {y}: {:?}", rows[y]);
    }
    // The inner labeled rows are grid lines across the plot (columns
    // 2..29), crossed by the columns of every tick of the step, 0.05: at
    // most one per column, each label on one (#1707), the frame's free
    // column after them
    assert_eq!(rows[2], "y ┄┊┊┊┄┊┊┊┄┊┊┊┄┊┊┊┊┄┊┊┊┄┊┊┊┄┄ ", "{rows:?}");
    assert_eq!(rows[1], "   ┊┊┊ ┊┊┊ ┊┊┊ ┊┊┊┊ ┊┊┊ ┊┊┊   ", "{rows:?}");
}

/// Chart's X labels stay inside the frame, whole: the last one is moved in
/// from the edge instead of being clipped by it (#1631)
#[test]
fn test_chart_last_x_label_is_whole() {
    let s = Series::new("D").data(vec![(0.0, 0.0), (12345.0, 1.0)]);
    let rows = render_rows(&plain().series(s), 40, 20);
    // The nice ticks 0..12000 by 2000, exact in `k` notation (#1659,
    // #1691); the last tick, 12000, is not the end of the axis
    assert_eq!(rows[19], "     0   2k   4k    6k   8k   10k   12k ");
    // A last tick on the plot's last column (38) is moved in to end on
    // the frame's free column
    let s = Series::new("D").data(vec![(0.0, 0.0), (100.0, 1.0)]);
    let rows = render_rows(&plain().series(s), 40, 20);
    assert_eq!(rows[19], "     0    20     40    60     80     100");
}

/// A custom template gets each tick to 15 significant digits, so a
/// computed tick reads `0.3`, not `0.30000000000000004` (#1664)
#[test]
fn test_chart_custom_axis_format_has_no_float_noise() {
    // 0.3 * 1 / 3 is 0.09999999999999999 in f64
    let s = Series::new("D").data(vec![(0.0, 0.0), (0.3, 1.0)]);
    let chart = plain().series(s).x_axis(
        Axis::new()
            .bounds(0.0, 0.3)
            .ticks(3)
            .grid(false)
            .format(AxisFormat::Custom("{}s".into())),
    );
    let rows = render_rows(&chart, 40, 20);
    assert_eq!(rows[19], "    0s        0.1s       0.2s       0.3s");
}

/// One row convention (#990): a Y label and the marks of its value are on
/// the same row, `max` on the top row, at every height. Points on 0..10
/// one apart, each in its own column; every labeled value's point is on
/// its label's row, and so is a line through them.
#[test]
fn test_chart_marks_and_y_labels_share_rows_at_every_height() {
    use revue::widget::data::chart::Marker;
    let points: Vec<(f64, f64)> = (0..=10).map(|v| (f64::from(v), f64::from(v))).collect();
    let chart = plain()
        .y_axis(Axis::new().grid(false))
        .series(Series::new("s").data(points).scatter().marker(Marker::Star));
    for h in 6..=30u16 {
        let rows = render_rows(&chart, 60, h);
        let plot_rows = usize::from(h) - 2;
        // Each point's row, by its column order (x = value)
        let mut stars: Vec<(usize, usize)> = (0..plot_rows)
            .flat_map(|y| {
                rows[y]
                    .chars()
                    .enumerate()
                    .filter(|&(_, c)| c == '★')
                    .map(move |(x, _)| (x, y))
                    .collect::<Vec<_>>()
            })
            .collect();
        stars.sort();
        assert_eq!(stars.len(), 11, "h={h}: {rows:#?}");
        let mut labeled = 0;
        for (y, row) in rows[..plot_rows].iter().enumerate() {
            let Some(label) = row.split_whitespace().next().filter(|w| !w.contains('★')) else {
                continue;
            };
            let value: usize = label.parse().unwrap();
            assert_eq!(stars[value].1, y, "h={h}: label {label}: {rows:#?}");
            labeled += 1;
        }
        assert!(labeled >= 2, "h={h}: {rows:#?}");
        // A line through the same points has a cell on each point's row
        // in its column, the row of its label
        let line = plain().y_axis(Axis::new().grid(false)).series(
            Series::new("s").data((0..=10).map(|v| (f64::from(v), f64::from(v))).collect()),
        );
        let line_rows = render_rows(&line, 60, h);
        for &(x, y) in &stars {
            let cell = line_rows[y].chars().nth(x).unwrap();
            assert!(
                matches!(cell, '╱' | '─' | '│'),
                "h={h} ({x}, {y}): {line_rows:#?}"
            );
        }
    }
}

/// Every X label sits on a grid line: the grid is drawn on every tick of
/// the step, at most one per column, as ScatterChart's, and the labels of
/// any gap are on multiples of that step (#1707). 0..130 on 22 columns
/// steps by 10; the labels step by 50, which a grid by 20 missed
#[test]
fn test_chart_x_labels_sit_on_grid_lines() {
    let chart = || {
        let s = Series::new("D").data(vec![(0.0, 0.0), (130.0, 0.0)]);
        plain().series(s).x_axis(Axis::new().ticks(10).grid(true))
    };
    for (width, grid, labels, ticks) in [
        (
            30,
            "       ┊ ┊ ┊┊ ┊ ┊┊ ┊ ┊┊ ┊ ┊   ",
            "      0      50      100      ",
            [14, 22],
        ),
        (
            33,
            "       ┊ ┊ ┊ ┊ ┊ ┊ ┊ ┊ ┊ ┊ ┊ ┊   ",
            "      0       50        100      ",
            [15, 25],
        ),
    ] {
        let rows = render_rows(&chart(), width, 12);
        assert_eq!(rows[11], labels, "{width}: {rows:#?}");
        for y in [0, 3, 5, 8, 9] {
            assert_eq!(rows[y], grid, "{width}, row {y}: {rows:#?}");
        }
        // The inner labels' ticks (each label centered on its own) are
        // grid columns on every plot row but the series' line (row 4)
        for x in ticks {
            for (y, row) in rows.iter().enumerate().take(10).filter(|&(y, _)| y != 4) {
                assert_eq!(row.chars().nth(x), Some('┊'), "{width}: ({x}, {y})");
            }
        }
    }
}

/// The vertical Y title has its own column left of the Y labels: no label
/// is overwritten, and the labels, plot and X labels move one column
/// right (#1708). Every cell pinned, at an offset too, and the title in
/// the Y axis color
#[test]
fn test_chart_y_title_has_its_own_column() {
    use revue::style::Color;
    let chart = || {
        plain()
            .y_axis(
                Axis::new()
                    .title("Value")
                    .grid(false)
                    .format(AxisFormat::Fixed(2))
                    .color(Color::RED),
            )
            .series(Series::new("Test").data(vec![(0.0, 0.0), (10.0, 10.0)]))
    };
    let buffer = render(&chart(), 30, 12);
    assert_eq!(
        rows(&buffer),
        [
            " 10.00                     ╱╱ ",
            "                         ╱╱   ",
            "V 8.00                ╱╱╱     ",
            "a 6.00             ╱╱╱        ",
            "l                ╱╱           ",
            "u 4.00        ╱╱╱             ",
            "e 2.00     ╱╱╱                ",
            "         ╱╱                   ",
            "  0.00 ╱╱                     ",
            "                              ",
            "                              ",
            "       0   2   4   6   8   10 ",
        ]
    );
    for y in 2..7 {
        assert_eq!(buffer.get(0, y).unwrap().fg, Some(Color::RED), "row {y}");
    }
    // Without the title the labels start in column 0
    let plain_rows = render_rows(
        &plain().series(Series::new("Test").data(vec![(0.0, 0.0), (10.0, 10.0)])),
        30,
        12,
    );
    assert_eq!(plain_rows[0], "10.00                      ╱╱ ");
    super::super::assert_same_when_offset(chart(), 30, 12);
}

/// `grid_style` draws Chart's grid lines in the `ChartGrid` glyphs, cell by
/// cell, where the unset chart draws `┄` and `┊`: every other cell, color
/// included, is kept; at an offset and in a narrow area (#1720)
#[test]
fn test_chart_grid_style_draws_each_style() {
    use super::super::{assert_grid_restyled, render_at};
    use revue::style::Color;
    let chart = || Chart::new().no_legend().series(diagonal());
    for area in [Rect::new(3, 2, 40, 20), Rect::new(0, 0, 16, 9)] {
        let base = render_at(&chart(), area);
        let (across, upright) = assert_grid_restyled(
            &base,
            |style| chart().grid_style(style),
            area,
            (Color::rgb(50, 50, 50), '┄', '┊'),
        );
        assert!(across > 0 && upright > 0, "{area:?}: {across} {upright}");
    }
    // The axes' switches still decide whether lines are drawn
    use revue::widget::data::chart::GridStyle;
    let off = plain().series(diagonal()).grid_style(GridStyle::Solid);
    assert_eq!(
        render_rows(&off, 40, 20),
        render_rows(&plain().series(diagonal()), 40, 20)
    );
}

/// Unset, Chart's grid is the dashed `┄` and `┊` it always drew (#1720)
#[test]
fn test_chart_grid_style_unset_is_unchanged() {
    let rows = render_rows(&Chart::new().no_legend().series(diagonal()), 16, 9);
    assert_eq!(
        rows,
        [
            "10   ┊ ┊ ┊ ┊ ╱╱ ",
            " 8 ┄┄┊┄┊┄┊┄╱╱┄┄ ",
            " 6 ┄┄┊┄┊┄╱╱┊┄┄┄ ",
            " 4 ┄┄┊┄╱╱┊┄┊┄┄┄ ",
            " 2 ┄┄╱╱┊┄┊┄┊┄┄┄ ",
            " 0 ╱╱┊┄┊┄┊┄┊┄┄┄ ",
            "     ┊ ┊ ┊ ┊    ",
            "                ",
            "   0         10 ",
        ]
    );
}
