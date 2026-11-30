//! BoxPlot axis label tests: values and group names

use super::super::{assert_same_when_offset, assert_zero_areas_draw_nothing, render, rows};
use super::{even_stats, row_chars};
use revue::render::Buffer;
use revue::widget::data::chart::BoxPlot;

#[test]
fn test_boxplot_value_axis_labels() {
    let bp = BoxPlot::new().group_stats("Data", even_stats());
    let rows = rows(&render(&bp, 40, 20));
    // Five labels from the padded max (105) down to the padded min (-5),
    // on the plot's rows 0..17 as the boxes (#990), formatted together
    // with one decimal and right-aligned (#1659)
    for (y, label) in [
        (0, "105.0 "),
        (4, " 77.5 "),
        (8, " 50.0 "),
        (12, " 22.5 "),
        (17, " -5.0 "),
    ] {
        assert!(rows[y].starts_with(label), "row {y}: {:?}", rows[y]);
    }
    let labeled = rows.iter().filter(|r| !r[..5].trim().is_empty()).count();
    assert_eq!(labeled, 5, "{rows:#?}");
}

#[test]
fn test_boxplot_category_labels() {
    let bp = BoxPlot::new()
        .group_stats("A", even_stats())
        .group_stats("B", even_stats());
    let rows = rows(&render(&bp, 40, 20));
    // Labels sit under their boxes: the groups split the 33 chart columns
    // (x = 6..39) into bands of 16, centered on 14 and 30
    let last: Vec<char> = rows[19].chars().collect();
    assert_eq!(last[14], 'A');
    assert_eq!(last[30], 'B');
    // The whiskers run down the same columns
    let whisker: Vec<char> = rows[3].chars().collect();
    assert_eq!((whisker[14], whisker[30]), ('│', '│'));
    assert_eq!(whisker.iter().filter(|&&c| c != ' ').count(), 2);
}

#[test]
fn test_boxplot_long_category_label_clipped() {
    let bp = BoxPlot::new().group("VeryLongGroupName", &[1.0, 2.0, 3.0]);
    let rows = rows(&render(&bp, 20, 10));
    // The value labels ("3.20" down to "0.80") are 4 columns wide, so the
    // chart starts at column 5, and the one group's band is its 14
    // columns. The name spreads over the free cell after the band and is
    // cut with `…` at the area's edge (#1692, #1699).
    assert_eq!(rows[9], "     VeryLongGroupN…");
}

/// A label of 65536+ columns is measured by its real width, not the width
/// cut to u16 (#1587): it is cut with `…` at the area's edge (#1692, #1699)
#[test]
fn test_boxplot_category_label_wider_than_u16() {
    for n in [65_536, 131_072] {
        let bp = BoxPlot::new().group("x".repeat(n), &[1.0, 2.0, 3.0]);
        let rows = rows(&render(&bp, 20, 10));
        assert_eq!(rows[9], format!("     {}…", "x".repeat(14)), "{n}");
    }
}

/// A horizontal plot's value label of 65536+ columns is measured without
/// wrapping to a small width (#1587): like any label wider than its slot
/// it is a lone `…`, both ends kept (#1659)
#[test]
fn test_boxplot_horizontal_value_label_wider_than_u16() {
    use revue::widget::data::chart::{Axis, AxisFormat};
    let axis = Axis::new().format(AxisFormat::Custom(format!("{}{{}}", "x".repeat(65_540))));
    let bp = BoxPlot::new()
        .group_stats("A", even_stats())
        .value_axis(axis)
        .horizontal();
    let buffer = render(&bp, 40, 20);
    assert_eq!(cols(&buffer, 19, 0, 40), format!("  …{}… ", " ".repeat(35)));
}

/// A horizontal plot's label column is as wide as the longest label up to
/// a third of the width; a label of 65536+ columns takes the third instead
/// of wrapping to a narrow column (#1587)
#[test]
fn test_boxplot_horizontal_label_column_for_a_label_wider_than_u16() {
    for n in [65_536, 65_537] {
        let bp = BoxPlot::new()
            .group_stats("x".repeat(n), even_stats())
            .horizontal();
        let buffer = render(&bp, 30, 10);
        // A 10-column label column, the label cut with `…` one column
        // before the chart, which starts at 11
        let row = (0..10u16)
            .find(|&y| row_chars(&buffer, y)[0] == 'x')
            .unwrap();
        assert_eq!(
            cols(&buffer, row, 0, 11),
            format!("{}… ", "x".repeat(9)),
            "{n}"
        );
    }
}

/// `n` groups with the same stats, labeled by `label(i)`
fn many(n: usize, label: impl Fn(usize) -> String) -> BoxPlot {
    (0..n).fold(BoxPlot::new(), |bp, i| {
        bp.group_stats(label(i), even_stats())
    })
}

/// A one-character label per group: `!`, `"`, `#`, ...
fn ascii(i: usize) -> String {
    char::from(b'!' + (i % 90) as u8).to_string()
}

/// Columns `from..to` of row `y`
fn cols(buffer: &Buffer, y: u16, from: usize, to: usize) -> String {
    row_chars(buffer, y)[from..to].iter().collect()
}

// 40x20 vertical: chart columns 6..39 (33), median row 8, label row 19.
// Each group needs a column; with one each, a box is a single `├` on the
// median row.

#[test]
fn test_boxplot_groups_that_exactly_fit_have_no_marker() {
    let buffer = render(&many(33, ascii), 40, 20);
    assert_eq!(cols(&buffer, 8, 6, 40), format!("{} ", "├".repeat(33)));
    let labels: String = (0..33).map(ascii).collect();
    assert_eq!(cols(&buffer, 19, 6, 40), format!("{labels} "));
}

#[test]
fn test_boxplot_groups_beyond_width_are_marked() {
    // 34 groups in 33 columns: 32 are drawn and `…` takes the last column
    let buffer = render(&many(34, ascii), 40, 20);
    assert_eq!(cols(&buffer, 8, 6, 40), format!("{}  ", "├".repeat(32)));
    let labels: String = (0..32).map(ascii).collect();
    assert_eq!(cols(&buffer, 19, 6, 40), format!("{labels}… "));
    // The `…` is styled like the labels
    let (label, marker) = (buffer.get(6, 19).unwrap(), buffer.get(38, 19).unwrap());
    assert_eq!(marker.fg, label.fg);
    assert!(marker.fg.is_some());
    // Nothing else is drawn in the reserved column
    assert!((0..19).all(|y| buffer.get(38, y).unwrap().symbol == ' '));
}

#[test]
fn test_boxplot_far_too_many_groups() {
    // 1000 groups in 20 chart columns (6..26): 19 drawn, `…` at 25. Each
    // name is cut to its one-column band, a lone `…` (#1692)
    let buffer = render(&many(1000, |i| format!("grp{i}")), 27, 20);
    assert_eq!(cols(&buffer, 8, 6, 27), format!("{}  ", "├".repeat(19)));
    assert_eq!(cols(&buffer, 19, 6, 27), format!("{}… ", "…".repeat(19)));
}

#[test]
fn test_boxplot_more_than_65535_groups() {
    // Group 65536 would wrap onto column 6
    let buffer = render(&many(70_000, ascii), 40, 20);
    assert_eq!(cols(&buffer, 8, 6, 40), format!("{}  ", "├".repeat(32)));
    let labels: String = (0..32).map(ascii).collect();
    assert_eq!(cols(&buffer, 19, 6, 40), format!("{labels}… "));
}

#[test]
fn test_boxplot_wide_label_next_to_the_marker() {
    // 32 of 34 groups drawn, one column each (6..37), `…` at 38. "한" is
    // 2 wide: each name is cut to its one-column band, a lone `…` (#1692),
    // so none reaches the marker's column
    let buffer = render(&many(34, |_| "한".into()), 40, 20);
    let at = |x| buffer.get(x, 19).unwrap().symbol;
    assert_eq!([at(36), at(37), at(38), at(39)], ['…', '…', '…', ' ']);

    // "a한" on group 31 (column 37) is cut to its band too; the
    // one-column names beside it are whole
    let buffer = render(
        &many(34, |i| if i == 31 { "a한".into() } else { "x".into() }),
        40,
        20,
    );
    let at = |x| buffer.get(x, 19).unwrap().symbol;
    assert_eq!(
        [at(35), at(36), at(37), at(38), at(39)],
        ['x', 'x', '…', '…', ' ']
    );
}

#[test]
fn test_boxplot_horizontal_groups_that_exactly_fit_have_no_marker() {
    // 40x20 horizontal, one-character labels: label column 0, chart columns
    // 2..39, rows 0..19 (19), value labels on row 19. A one-row box is a
    // single `┬` on its median column.
    let buffer = render(&many(19, ascii).horizontal(), 40, 20);
    let median = row_chars(&buffer, 0)
        .iter()
        .position(|&c| c == '┬')
        .unwrap();
    for y in 0..19u16 {
        assert_eq!(row_chars(&buffer, y)[0].to_string(), ascii(y as usize));
        assert_eq!(row_chars(&buffer, y)[median], '┬', "row {y}");
    }
}

#[test]
fn test_boxplot_horizontal_groups_beyond_height_are_marked() {
    for n in [20, 1000, 70_000] {
        let buffer = render(&many(n, ascii).horizontal(), 40, 20);
        let median = row_chars(&buffer, 0)
            .iter()
            .position(|&c| c == '┬')
            .unwrap();
        for y in 0..18u16 {
            assert_eq!(
                row_chars(&buffer, y)[0].to_string(),
                ascii(y as usize),
                "{n}"
            );
            assert_eq!(row_chars(&buffer, y)[median], '┬', "{n} row {y}");
        }
        // `…` takes the last chart row in the label column; nothing else
        // is drawn on that row
        assert_eq!(
            cols(&buffer, 18, 0, 40),
            format!("…{}", " ".repeat(39)),
            "{n}"
        );
        assert_eq!(buffer.get(0, 18).unwrap().fg, buffer.get(0, 0).unwrap().fg);
    }
}

#[test]
fn test_boxplot_horizontal_wide_labels_above_the_marker() {
    let buffer = render(&many(20, |_| "한글".into()).horizontal(), 40, 20);
    let at = |x, y| buffer.get(x, y).unwrap().symbol;
    assert_eq!(
        (0..5).map(|x| at(x, 17)).collect::<Vec<_>>(),
        ['한', '\0', '글', '\0', ' ']
    );
    assert_eq!(
        (0..5).map(|x| at(x, 18)).collect::<Vec<_>>(),
        ['…', ' ', ' ', ' ', ' ']
    );
}

#[test]
fn test_boxplot_groups_left_out_zero_area_and_offset() {
    let bp = many(100, |i| format!("{i}"));
    assert_zero_areas_draw_nothing(&bp);
    assert_zero_areas_draw_nothing(&bp.clone().horizontal());
    assert_same_when_offset(bp.clone(), 40, 20);
    assert_same_when_offset(bp.horizontal(), 40, 20);
}

/// A vertical plot of `even_stats` (padded to -10..110) in 30x12 with
/// value labels of `format` (in red) and one group "A"
fn value_labeled(format: &str) -> Buffer {
    use revue::style::Color;
    use revue::widget::data::chart::{Axis, AxisFormat};
    let axis = Axis::new()
        .ticks(4)
        .color(Color::RED)
        .format(AxisFormat::Custom(format.into()));
    render(
        &BoxPlot::new()
            .group_stats("A", even_stats())
            .value_axis(axis),
        30,
        12,
    )
}

/// The value label column is as wide as the widest label, at most a third
/// of the area, with a gap column before the chart (#1614)
#[test]
fn test_boxplot_value_label_column_fits_the_widest_label() {
    // "105" .. "-5": 4 columns ("77.5"), right-aligned, the chart at
    // 5..28, "A" centered on 17
    let rows = rows(&value_labeled("{}"));
    for (y, label) in [
        (0, " 105"),
        (2, "77.5"),
        (4, "  50"),
        (6, "22.5"),
        (9, "  -5"),
    ] {
        assert_eq!(&rows[y][..5], format!("{label} "), "row {y}");
    }
    assert_eq!(rows[11], format!("{}A{}", " ".repeat(17), " ".repeat(12)));
}

/// A custom label is opaque: one wider than the column is a lone `…`,
/// never part of it (#1659)
#[test]
fn test_boxplot_value_labels_past_a_third_are_a_lone_ellipsis() {
    use revue::style::Color;
    // "77.5abcdefghij" is 14 columns, past the 10 of the column: the
    // chart at 11..29, "A" centered on 20
    let buffer = value_labeled("{}abcdefghij");
    let rows = rows(&buffer);
    for y in [0, 2, 4, 6, 9] {
        assert_eq!(cols(&buffer, y, 0, 11), "         … ", "row {y}");
    }
    assert_eq!(buffer.get(9, 0).unwrap().fg, Some(Color::RED));
    assert_eq!(rows[11], format!("{}A{}", " ".repeat(20), " ".repeat(9)));
}

/// A horizontal plot's value axis keeps both ends: on a collision an inner
/// label is left out, never the maximum (#1661)
#[test]
fn test_boxplot_horizontal_value_axis_keeps_the_maximum() {
    let bp = BoxPlot::new()
        .group("a", &[10000.0, 20000.0, 30000.0])
        .horizontal();
    let rows = rows(&render(&bp, 28, 8));
    assert_eq!(rows[7], "  9000      20000     31000 ");
}

/// Group names on one-column bands spread over the free cells of the label
/// row (#1699): 33 groups in the 33 chart columns 6..39
#[test]
fn test_boxplot_names_spread_on_one_column_bands() {
    // Only group 10 (column 16) is named: centered on its band, 13..19
    let buffer = render(
        &many(33, |i| {
            if i == 10 {
                "Median".into()
            } else {
                String::new()
            }
        }),
        40,
        20,
    );
    assert_eq!(
        cols(&buffer, 19, 0, 40),
        format!("{}Median{}", " ".repeat(13), " ".repeat(21))
    );
    // Every third group is "ab": each takes its band and the free column
    // before it, one free column between names; the first is cut at the
    // chart's left edge
    let buffer = render(
        &many(34, |i| {
            if i % 3 == 0 {
                "ab".into()
            } else {
                String::new()
            }
        }),
        40,
        20,
    );
    // 34 groups: 32 drawn (6..37), `…` at 38; names at 6, 9, .., 36
    let mut want = format!("{}…", " ".repeat(6));
    for _ in 0..10 {
        want.push_str(" ab");
    }
    want.push_str(" … ");
    assert_eq!(cols(&buffer, 19, 0, 40), want);
}

/// Wide (Hangul) group names on one-column bands are cut on cell
/// boundaries (#1699)
#[test]
fn test_boxplot_hangul_names_on_one_column_bands() {
    // Every third group is "한"
    let buffer = render(
        &many(33, |i| {
            if i % 3 == 0 {
                "한".into()
            } else {
                String::new()
            }
        }),
        40,
        20,
    );
    let at = |x| buffer.get(x, 19).unwrap().symbol;
    // 한 (2 wide) centered on band x starts at x - 1: group 0's room is
    // its own column (6), so `…`; the others take x - 1..x + 1
    assert_eq!(
        [at(5), at(6), at(7), at(8), at(9), at(10)],
        [' ', '…', ' ', '한', '\0', ' ']
    );
    // Group 30 (column 36) is the last named one: 35..37, then blanks
    assert_eq!(
        [at(35), at(36), at(37), at(38), at(39)],
        ['한', '\0', ' ', ' ', ' ']
    );
    assert_same_when_offset(
        many(33, |i| {
            if i % 3 == 0 {
                "한글".into()
            } else {
                "x".into()
            }
        }),
        40,
        20,
    );
}
