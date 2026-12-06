//! Vertical BarChart tests: bars, values and labels

use super::super::{render, render_rows, rows};
use revue::widget::data::chart::BarChart;

#[test]
fn test_barchart_render_vertical() {
    // 10 rows: 1 value row, 8 bar rows, 1 label row
    let chart = BarChart::new()
        .bar("A", 50.0)
        .bar("B", 100.0)
        .vertical()
        .max(100.0)
        .bar_width(3);
    let rows = render_rows(&chart, 20, 10);
    let expected = [
        "    100", // value above the full-height bar
        "    ███",
        "    ███",
        "    ███",
        "50  ███", // value directly above the half-height bar
        "███ ███",
        "███ ███",
        "███ ███",
        "███ ███",
        " A   B", // names centered on their bars (#1699)
    ];
    for (y, want) in expected.iter().enumerate() {
        assert_eq!(rows[y].trim_end(), *want, "row {y}: {rows:#?}");
    }
}

#[test]
fn test_barchart_vertical_without_values() {
    let chart = BarChart::new()
        .bar("A", 100.0)
        .vertical()
        .show_values(false)
        .bar_width(2);
    let rows = render_rows(&chart, 10, 5);
    // 4 bar rows, 1 label row
    for row in &rows[..4] {
        assert_eq!(row.trim_end(), "██");
    }
    assert_eq!(rows[4].trim_end(), "A");
}

#[test]
fn test_barchart_vertical_negative_values_use_magnitude() {
    let chart = BarChart::new()
        .bar("A", -100.0)
        .bar("B", -50.0)
        .vertical()
        .show_values(false);
    let rows = render_rows(&chart, 10, 5);
    // 4 bar rows: A full height, B half height
    assert_eq!(rows[0].trim_end(), "█");
    assert_eq!(rows[1].trim_end(), "█");
    assert_eq!(rows[2].trim_end(), "█ █");
    assert_eq!(rows[3].trim_end(), "█ █");
    assert_eq!(rows[4].trim_end(), "A B");
}

/// A name spreads over the free cells of the label row and is cut with
/// `…` only at the area's edge (#1692, #1699)
#[test]
fn test_barchart_vertical_long_labels_truncated() {
    let chart = BarChart::new()
        .bar("VeryLongLabel", 50.0)
        .vertical()
        .bar_width(5)
        .max(100.0);
    let rows = render_rows(&chart, 10, 10);
    assert_eq!(rows[9], "VeryLongL…");
}

/// A value spreads over the free cells of its row, centered on its bar
/// (#1693); one that still does not fit is a lone `…`, never its leading
/// digits (#1659, #1660)
#[test]
fn test_barchart_vertical_values_are_never_cut() {
    // bar_width(1), gap 1: A at 0, B at 2; 6 rows = value, 4 bars, label
    // A's value is alone on row 0, over B's columns
    let chart = BarChart::new().bar("A", 150.0).bar("B", 5.0).vertical();
    let rows = render_rows(&chart, 10, 6);
    assert_eq!(rows[0], "150       ");
    assert_eq!(rows[3], "█ 5       ");
    assert_eq!(rows[5], "A B       ");

    // Values on one row keep their own bars' columns; the last bar's value
    // ends at the area's last column
    let chart = BarChart::new()
        .bar("A", 150.0)
        .bar("B", 150.0)
        .vertical()
        .bar_width(3)
        .max(150.0);
    let rows = render_rows(&chart, 7, 6);
    assert_eq!(rows[0], "150 150");
    let rows = render_rows(&chart.clone().bar_width(2).gap(0), 4, 6);
    assert_eq!(rows[0], "… … ");
}

/// Three 3-wide bars with a 1-column gap, A at 0..3, B at 4..7, C at 8..11
fn abc() -> BarChart {
    BarChart::new()
        .bar("A", 1.0)
        .bar("B", 1.0)
        .bar("C", 1.0)
        .vertical()
        .show_values(false)
        .bar_width(3)
}

#[test]
fn test_barchart_vertical_bars_that_exactly_fit_have_no_marker() {
    let rows = render_rows(&abc(), 11, 3);
    assert_eq!(rows[0], "███ ███ ███");
    assert_eq!(rows[1], "███ ███ ███");
    assert_eq!(rows[2], " A   B   C ");
}

#[test]
fn test_barchart_vertical_bars_beyond_width_are_marked() {
    // C would need 8..11: `…` takes its first column, the rest stays blank
    let buffer = render(&abc(), 10, 3);
    let rows = rows(&buffer);
    assert_eq!(rows[0], "███ ███   ");
    assert_eq!(rows[1], "███ ███   ");
    assert_eq!(rows[2], " A   B  … ");
    // Styled like the labels: no color of its own
    assert_eq!(buffer.get(8, 2).unwrap().fg, buffer.get(5, 2).unwrap().fg);
}

#[test]
fn test_barchart_vertical_marker_replaces_a_bar_at_the_edge() {
    // B fits exactly (4..7) but leaves no column for the `…`, so B gives
    // its slot to it
    let rows = render_rows(&abc(), 7, 3);
    assert_eq!(rows[0], "███    ");
    assert_eq!(rows[1], "███    ");
    assert_eq!(rows[2], " A  …  ");
}

#[test]
fn test_barchart_vertical_one_column_shows_only_the_marker() {
    assert_eq!(
        render_rows(&abc(), 1, 3),
        ["", "", "…"].map(|r| format!("{r:1}"))
    );
}

#[test]
fn test_barchart_vertical_far_too_many_bars() {
    // 1000 one-column bars with a gap in 20 columns: 9 bars at 0, 2, .., 16,
    // `…` at 18 and column 19 blank
    let chart = BarChart::new()
        .data((0..1000).map(|i| (((b'a' + (i % 26) as u8) as char).to_string(), 1.0)))
        .vertical()
        .show_values(false);
    let rows = render_rows(&chart, 20, 2);
    assert_eq!(rows[0], "█ █ █ █ █ █ █ █ █   ");
    assert_eq!(rows[1], "a b c d e f g h i … ");
}

#[test]
fn test_barchart_vertical_more_than_65535_bars() {
    let chart = BarChart::new()
        .data((0..70_000).map(|_| ("x", 1.0)))
        .vertical()
        .gap(0)
        .show_values(false);
    let rows = render_rows(&chart, 20, 2);
    assert_eq!(rows[0], format!("{}{}", "█".repeat(19), " "));
    assert_eq!(rows[1], format!("{}…", "x".repeat(19)));
}

#[test]
fn test_barchart_vertical_wide_labels_next_to_the_marker() {
    let chart = BarChart::new()
        .data([("한", 1.0), ("글", 1.0), ("자", 1.0)])
        .vertical()
        .gap(0)
        .bar_width(2)
        .show_values(false);
    // 6 columns needed, 5 given: two bars, `…` at 4
    let buffer = render(&chart, 5, 2);
    let label: Vec<_> = (0..5).map(|x| buffer.get(x, 1).unwrap().symbol).collect();
    assert_eq!(label, ['한', '\0', '글', '\0', '…']);
    assert_eq!(rows(&buffer)[0], "████ ");
}

/// The values are one set of numbers formatted together, each in its own
/// room on its row: a value that does not fit is shortened, never cut to
/// its leading digits (#1660, #1693)
#[test]
fn test_barchart_vertical_values_are_shortened_together() {
    // bar_width(1), gap 3: A at 0, B at 4. On one row, A keeps its bar's
    // columns and the gap but one (3); B has up to the area's edge (6).
    // Both share the short form A needs.
    let chart = BarChart::new()
        .bar("A", 12345.0)
        .bar("B", -12345.0)
        .vertical()
        .gap(3);
    let rows = render_rows(&chart, 10, 6);
    assert_eq!(rows[0], "12k -12k  ");
    // A slot of 5 holds both in full
    let rows = render_rows(&chart.gap(5), 12, 6);
    assert_eq!(rows[0], "12345 -12345");
    // Values on different rows each take their free cells: -12 spreads
    // left of its bar, up to A's bar
    let chart = BarChart::new()
        .bar("A", 12345.0)
        .bar("B", -12.0)
        .vertical()
        .gap(3);
    let rows = render_rows(&chart, 10, 6);
    assert_eq!(rows[0], "12345     ");
    assert_eq!(rows[3], "█  -12    ");
    // The area's edge bounds the last value: no form of 150 fits one
    // column, so B's is a lone `…`, and A's stays whole
    let chart = BarChart::new()
        .bar("A", 150.0)
        .bar("B", 150.0)
        .vertical()
        .gap(3);
    assert_eq!(render_rows(&chart, 5, 6)[0], "150 …");
}

/// A value spreads over the free cells of its row, centered on its bar,
/// before it is shortened: a neighbor's columns are free above that
/// neighbor's bar (#1693)
#[test]
fn test_barchart_vertical_values_spread_over_free_cells() {
    // The issue's chart: bar_width 1, gap 1, A at 0, B at 2. 12345 is
    // alone on row 0; -12 is on row 3, left of B up to A's bar.
    let chart = BarChart::new()
        .bar("A", 12345.0)
        .bar("B", -12.0)
        .vertical()
        .show_values(true);
    let rows = render_rows(&chart, 10, 6);
    let expected = [
        "12345     ",
        "█         ",
        "█         ",
        "█-12      ",
        "█         ",
        "A B       ",
    ];
    assert_eq!(rows, expected, "{rows:#?}");

    // B's bar reaches the row of A's and C's values: A has only its own
    // columns (0..2), C those right of B (3..7). The three are formatted
    // together in the short form A's room takes.
    let chart = BarChart::new()
        .bar("A", 1500.0)
        .bar("B", 10000.0)
        .bar("C", 1500.0)
        .vertical();
    let rows = render_rows(&chart, 7, 6);
    // Bars A and C are 1500 / 10000 of 4 rows: none, their values on the
    // bar area's last row
    let expected = [
        " 10k   ", //
        "  █    ",
        "  █    ",
        "2k█ 2k ",
        "  █    ",
        "A B C  ",
    ];
    assert_eq!(rows, expected, "{rows:#?}");

    // A value at the area's last column ends there, moved left from its
    // centered place
    let chart = BarChart::new()
        .bar("A", 1.0)
        .bar("B", 1.0)
        .bar("C", 1000.0)
        .vertical();
    let rows = render_rows(&chart, 5, 6);
    assert_eq!(rows[0], " 1000", "{rows:#?}");
    assert_eq!(rows[3], "1 1 █", "{rows:#?}");
}

/// One-column bars with names of `names`, gap `gap`, no values
fn named(names: &[&str], gap: u16) -> BarChart {
    BarChart::new()
        .data(names.iter().map(|n| (*n, 1.0)))
        .vertical()
        .gap(gap)
        .show_values(false)
}

/// The issue's chart (#1699): one-column bars one column apart leave no
/// free cell between Mon and Tue or Tue and Wed, so those two are `…`;
/// Wed takes the free cells after its bar
#[test]
fn test_barchart_vertical_names_issue_repro() {
    let chart = BarChart::new()
        .bar("Mon", 1.0)
        .bar("Tue", 2.0)
        .bar("Wed", 3.0)
        .vertical();
    let rows = render_rows(&chart, 20, 8);
    let expected = [
        "    3               ",
        "    █               ",
        "  2 █               ",
        "  █ █               ",
        "1 █ █               ",
        "█ █ █               ",
        "█ █ █               ",
        "… … Wed             ",
    ];
    assert_eq!(rows, expected, "{rows:#?}");
}

/// A name spreads over the columns a neighbor's shorter name leaves free,
/// halfway toward that name with one free column between (#1699)
#[test]
fn test_barchart_vertical_names_spread_over_free_cells() {
    // gap 3: bars at 0, 4, 8, each owning its column and two gap columns.
    // Mon is centered on its bar (3..6); A keeps 0..2, column 2 stays free
    let rows = render_rows(&named(&["A", "Mon", "B"], 3), 12, 2);
    assert_eq!(rows[1], "A  Mon  B   ");
    // A long name next to short ones: Tuesday gets column 3 of A's
    // free columns and its own 4..7, and is cut there; B ends its room
    let rows = render_rows(&named(&["A", "Tuesday", "B"], 3), 12, 2);
    assert_eq!(rows[1], "A  Tue… B   ");
    // An empty name leaves its columns free
    let rows = render_rows(&named(&["", "Tuesday", ""], 3), 12, 2);
    assert_eq!(rows[1], " Tuesday    ");
}

/// Long names next to long names keep only their own columns and are cut
/// with `…`; the last one takes the free cells up to the area's last
/// column (#1699)
#[test]
fn test_barchart_vertical_long_names_blocked_by_long_neighbors() {
    let rows = render_rows(&named(&["Monday", "Tuesday", "Friday"], 3), 12, 2);
    assert_eq!(rows[1], "Mo… Tu… Fri…");
    // A name that fits is moved left from its centered place to end at
    // the area's last column
    let chart = BarChart::new()
        .bar("A", 1.0)
        .bar("Bcde", 1.0)
        .vertical()
        .bar_width(3)
        .show_values(false);
    let rows = render_rows(&chart, 7, 2);
    assert_eq!(rows, ["███ ███", " A Bcde"], "{rows:#?}");
}

/// A name stops one column before the `…` of left-out bars (#1699)
#[test]
fn test_barchart_vertical_names_stop_before_the_marker() {
    // gap 3, 3 bars need 9 columns; 8 given: bars at 0 and 4, `…` at 8
    // is past the area, so B gives its slot: `…` at 4, Monday ends at 2
    let rows = render_rows(&named(&["Monday", "Tuesday", "C"], 3), 8, 2);
    assert_eq!(rows[1], "Mo… …   ");
    // 9 columns: A and B drawn, `…` at 8; Tuesday ends at column 7
    let rows = render_rows(&named(&["A", "Tuesday", "C", "D"], 3), 9, 2);
    assert_eq!(rows[1], "A  Tue… …");
}

/// Wide (Hangul) names are cut on cell boundaries: never half a glyph
/// at a room's edge (#1699)
#[test]
fn test_barchart_vertical_hangul_names_spread() {
    let symbols = |chart: &BarChart, width: u16| -> Vec<char> {
        let buffer = render(chart, width, 2);
        (0..width)
            .map(|x| buffer.get(x, 1).unwrap().symbol)
            .collect()
    };
    // gap 3: 한글 (4 wide) centered on its bar at 4 takes 3..7 next to
    // one-column names
    assert_eq!(
        symbols(&named(&["a", "한글", "b"], 3), 12),
        ['a', ' ', ' ', '한', '\0', '글', '\0', ' ', 'b', ' ', ' ', ' ']
    );
    // A 3-column room holds `한…`, a 2-column room only `…`
    assert_eq!(
        symbols(&named(&["a", "한글한", "b"], 3), 12),
        ['a', ' ', ' ', '한', '\0', '…', ' ', ' ', 'b', ' ', ' ', ' ']
    );
    assert_eq!(
        symbols(&named(&["한", "한글", "한"], 2), 9),
        ['한', '\0', ' ', '…', ' ', ' ', '한', '\0', ' ']
    );
    // At the area's last column: 한글 in a 3-column room is `한…`
    assert_eq!(
        symbols(&named(&["a", "한글"], 1), 5),
        ['a', ' ', '한', '\0', '…']
    );
}

/// Spread names draw the same at an offset, and nothing in zero areas
#[test]
fn test_barchart_vertical_names_offset_and_zero_areas() {
    use super::super::{assert_same_when_offset, assert_zero_areas_draw_nothing};
    let chart = named(&["A", "Tuesday", "B", "한글한"], 3);
    assert_zero_areas_draw_nothing(&chart);
    assert_same_when_offset(chart, 14, 3);
}
