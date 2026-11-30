//! Horizontal BarChart tests: labels, bars, values, widths, gaps and colors

use super::super::{render, render_at, render_rows, rows};
use super::bar;
use proptest::prelude::*;
use revue::layout::Rect;
use revue::style::Color;
use revue::widget::data::chart::BarChart;

#[test]
fn test_barchart_render_horizontal() {
    // label width 1, value column a space and the widest value "100"
    // (#1659), bar area = 40 - (1 + 2 + 4) = 33
    let chart = BarChart::new().bar("A", 50.0).bar("B", 100.0).max(100.0);
    let rows = render_rows(&chart, 40, 5);
    assert_eq!(rows[0], format!("A {} 50{}", bar(16), " ".repeat(19)));
    assert!(rows[1].trim().is_empty(), "default gap is one row");
    assert_eq!(rows[2], format!("B {} 100 ", bar(33)));
}

#[test]
fn test_barchart_negative_values_use_magnitude() {
    let chart = BarChart::new().bar("A", -50.0).bar("B", 100.0);
    let rows = render_rows(&chart, 40, 3);
    assert_eq!(rows[0].trim_end(), format!("A {} -50", bar(16)));
    assert_eq!(rows[2], format!("B {} 100 ", bar(33)));
}

#[test]
fn test_barchart_bar_width_rows() {
    let chart = BarChart::new().bar("A", 100.0).bar("B", 100.0).bar_width(2);
    let rows = render_rows(&chart, 40, 6);
    for (y, row) in rows.iter().enumerate() {
        // rows 0-1: A, row 2: gap, rows 3-4: B
        assert_eq!(row.contains('█'), y != 2 && y != 5, "row {y}: {row:?}");
    }
    assert!(rows[0].starts_with('A'));
    assert!(rows[1].starts_with(' '));
    assert!(rows[3].starts_with('B'));
}

#[test]
fn test_barchart_bar_width_zero_clamps_to_one() {
    let zero = render_rows(
        &BarChart::new().bar("A", 1.0).bar("B", 1.0).bar_width(0),
        20,
        4,
    );
    let one = render_rows(
        &BarChart::new().bar("A", 1.0).bar("B", 1.0).bar_width(1),
        20,
        4,
    );
    assert_eq!(zero, one);
    assert!(zero[0].contains('█'));
}

#[test]
fn test_barchart_gap() {
    let chart = BarChart::new().bar("A", 1.0).bar("B", 1.0).gap(5);
    let rows = render_rows(&chart, 20, 8);
    assert!(rows[0].starts_with('A'));
    assert!(rows[6].starts_with('B'));
    assert!(rows[1..6].iter().all(|r| r.trim().is_empty()));
}

#[test]
fn test_barchart_gap_zero() {
    let chart = BarChart::new().bar("A", 1.0).bar("B", 1.0).gap(0);
    let rows = render_rows(&chart, 20, 2);
    assert!(rows[0].starts_with('A'));
    assert!(rows[1].starts_with('B'));
}

#[test]
fn test_barchart_show_values_false() {
    // The value column is " 50": bar area 40 - (1 + 2 + 3) = 34
    let shown = render_rows(&BarChart::new().bar("A", 50.0), 40, 1);
    assert_eq!(shown[0], format!("A {} 50 ", bar(34)));

    let hidden = render_rows(&BarChart::new().bar("A", 50.0).show_values(false), 40, 1);
    assert!(!hidden[0].contains('5'));
    // Without the value column the bar area grows to 40 - (1 + 2) = 37
    assert_eq!(hidden[0].trim_end(), format!("A {}", bar(37)));
}

#[test]
fn test_barchart_show_values_toggle() {
    let chart = BarChart::new()
        .bar("A", 50.0)
        .show_values(false)
        .show_values(true);
    assert_eq!(render_rows(&chart, 40, 1)[0], format!("A {} 50 ", bar(34)));
}

#[test]
fn test_barchart_fg_and_bar_colors() {
    let chart = BarChart::new()
        .fg(Color::YELLOW)
        .bar("A", 10.0)
        .bar_colored("B", 10.0, Color::RED);
    let buffer = render(&chart, 30, 3);
    assert_eq!(buffer.get(2, 0).unwrap().fg, Some(Color::YELLOW));
    assert_eq!(buffer.get(2, 2).unwrap().fg, Some(Color::RED));
}

#[test]
fn test_barchart_default_fg_is_cyan() {
    let buffer = render(&BarChart::new().bar("A", 10.0), 30, 1);
    assert_eq!(buffer.get(2, 0).unwrap().fg, Some(Color::CYAN));
}

#[test]
fn test_barchart_label_width() {
    let chart = BarChart::new()
        .bar("A", 100.0)
        .label_width(10)
        .show_values(false);
    let rows = render_rows(&chart, 40, 1);
    // Label right-aligned in 10 columns, bar starts at column 11 and fills
    // 40 - (10 + 2) = 28 cells
    assert_eq!(rows[0].trim_end(), format!("{:>10} {}", "A", bar(28)));
}

#[test]
fn test_barchart_long_labels_truncated() {
    // Label width is capped at a third of the area width (10 / 3 = 3)
    // A name is cut with `…` (#1692)
    let chart = BarChart::new().bar("Very Long Label", 50.0).max(100.0);
    let rows = render_rows(&chart, 10, 1);
    assert!(rows[0].starts_with("Ve… "), "{rows:?}");
}

/// Three bars, one row each with a one-row gap: A at 0, B at 2, C at 4
fn abc() -> BarChart {
    BarChart::new()
        .bar("A", 1.0)
        .bar("B", 1.0)
        .bar("C", 1.0)
        .show_values(false)
}

#[test]
fn test_barchart_rows_that_exactly_fit_have_no_marker() {
    // Bar area: 6 - (1 + 2) = 3 columns
    let rows = render_rows(&abc(), 6, 5);
    assert_eq!(rows, ["A ███ ", "      ", "B ███ ", "      ", "C ███ "]);
    // A bar whose first row fits is drawn, its other rows clipped
    let rows = render_rows(&abc().bar_width(2).gap(0), 6, 5);
    assert_eq!(rows, ["A ███ ", "  ███ ", "B ███ ", "  ███ ", "C ███ "]);
}

#[test]
fn test_barchart_rows_beyond_area_are_marked() {
    // C would start on row 4: the `…` stands in the first left-out bar's
    // place, the first row of its slot, so B gives its slot to it
    let rows = render_rows(&abc(), 6, 4);
    assert_eq!(rows, ["A ███ ", "      ", "…     ", "      "]);
    let rows = render_rows(&abc(), 6, 3);
    assert_eq!(rows, ["A ███ ", "      ", "…     "]);
    // Two-row bars: C would start on row 4 of 4
    let rows = render_rows(&abc().bar_width(2).gap(0), 6, 4);
    assert_eq!(rows, ["A ███ ", "  ███ ", "…     ", "      "]);
}

#[test]
fn test_barchart_one_row_shows_only_the_marker() {
    assert_eq!(render_rows(&abc(), 6, 1), ["…     "]);
}

#[test]
fn test_barchart_marker_is_right_aligned_with_the_labels() {
    let chart = BarChart::new()
        .bar("Mon", 1.0)
        .bar("Tue", 1.0)
        .label_width(4)
        .gap(0)
        .show_values(false);
    let buffer = render(&chart, 8, 1);
    assert_eq!(super::super::rows(&buffer), ["   …    "]);
    // Styled like the labels: no color of its own
    assert_eq!(buffer.get(3, 0).unwrap().fg, None);
}

#[test]
fn test_barchart_far_too_many_and_more_than_65535_rows() {
    for n in [1000, 70_000] {
        let chart = BarChart::new()
            .data((0..n).map(|_| ("x", 1.0)))
            .gap(0)
            .show_values(false);
        let rows = render_rows(&chart, 4, 20);
        assert_eq!(rows[..19], vec!["x █ "; 19][..], "{n}");
        assert_eq!(rows[19], "…   ", "{n}");
    }
}

#[test]
fn test_barchart_wide_labels_above_the_marker() {
    let chart = BarChart::new()
        .data([("한글", 1.0), ("글", 1.0), ("자", 1.0)])
        .gap(0)
        .show_values(false);
    let buffer = render(&chart, 12, 2);
    let at = |x, y| buffer.get(x, y).unwrap().symbol;
    // Label column 4 wide; the `…` sits under the labels' last column
    assert_eq!(
        (0..5).map(|x| at(x, 0)).collect::<Vec<_>>(),
        ['한', '\0', '글', '\0', ' ']
    );
    assert_eq!(
        (0..5).map(|x| at(x, 1)).collect::<Vec<_>>(),
        [' ', ' ', ' ', '…', ' ']
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Horizontal bars are as long as their magnitude allows: never past
    /// the area, and a larger magnitude never draws a shorter bar.
    #[test]
    fn test_barchart_bar_lengths_follow_the_values(
        values in prop::collection::vec(-1e6f64..1e6, 1..10),
        w in 12u16..80,
    ) {
        let chart = BarChart::new()
            .data(values.iter().map(|&v| ("x", v)))
            .gap(0)
            .show_values(false);
        let rows = render_rows(&chart, w, values.len() as u16);
        let lengths: Vec<usize> = rows.iter().map(|r| r.chars().filter(|&c| c == '█').count()).collect();
        for (i, a) in values.iter().enumerate() {
            prop_assert!(lengths[i] < w as usize);
            for (j, b) in values.iter().enumerate() {
                if a.abs() > b.abs() {
                    prop_assert!(lengths[i] >= lengths[j], "{a} drew {} and {b} drew {}", lengths[i], lengths[j]);
                }
            }
        }
    }
}

/// A label of 65536 columns is not measured as 0: the label column takes
/// its limit, a third of the width, and the label is cut to it with `…`
/// (#1692); inside an area at an offset (#1596)
#[test]
fn test_barchart_horizontal_label_wider_than_u16() {
    let chart = BarChart::new().bar("b".repeat(65_536), 10.0).bar("B", 5.0);
    let rows = rows(&render_at(&chart, Rect::new(3, 2, 30, 4)));
    assert_eq!(rows[2], format!("   {}… {} 10   ", "b".repeat(9), bar(15)));
    assert_eq!(
        rows[4],
        format!("{}B {} 5{}", " ".repeat(12), bar(7), " ".repeat(12))
    );
    for y in [0, 1, 3, 5, 6, 7] {
        assert!(rows[y].trim().is_empty(), "row {y}: {:?}", rows[y]);
    }
}

/// The value column is a space and the widest value, so no value is cut
/// at the area's edge; past a third of the area the values are shortened
/// together (#1660)
#[test]
fn test_barchart_horizontal_values_are_never_cut() {
    let chart = BarChart::new().bar("A", 123_456.0).bar("B", -7.0).gap(0);
    // " 123456": 7 columns, bar area 30 - (1 + 2 + 7) = 20
    let rows = render_rows(&chart, 30, 2);
    assert_eq!(rows[0], format!("A {} 123456 ", bar(20)));
    assert_eq!(rows[1], format!("B  -7{}", " ".repeat(25)));
    // 15 columns: the values get a third, 5 with the space: thousands
    // for the whole column, -7 rounding to 0 (#1659)
    let rows = render_rows(&chart, 15, 2);
    assert_eq!(rows[0], format!("A {} 123k ", bar(7)));
    assert_eq!(rows[1], format!("B  0k{}", " ".repeat(10)));
}
