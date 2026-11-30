//! PieChart label tests

use super::super::render_rows;
use super::halves;
use revue::widget::data::chart::{PieChart, PieLabelStyle};

#[test]
fn test_pie_labels() {
    // 80x20: radius 18 around (40, 10). Labels sit at 1.3x the radius on
    // each slice's middle angle: A (right) at x=63, B (left) ending at x=16
    let text = |style| render_rows(&halves().labels(style), 80, 20);
    let percent = text(PieLabelStyle::Percent);
    let at = |x: usize| percent[10].chars().skip(x).take(3).collect::<String>();
    assert_eq!(at(63), "50%", "{percent:#?}");
    assert_eq!(at(13), "50%", "{percent:#?}");
    assert_eq!(text(PieLabelStyle::Value)[10].matches("50.0").count(), 2);
    let label = &text(PieLabelStyle::Label)[10];
    assert_eq!(label.matches('A').count(), 1);
    assert_eq!(label.matches('B').count(), 1);
    let both = &text(PieLabelStyle::LabelPercent)[10];
    assert!(both.contains("A (50%)"), "{both}");
    assert!(both.contains("B (50%)"), "{both}");
}

#[test]
fn test_pie_labels_none_draws_no_text() {
    let rows = render_rows(&halves(), 80, 20);
    assert!(rows.iter().all(|r| r.chars().all(|c| c == ' ' || c == '█')));
}

/// A NaN, infinite or negative slice's share is 0%, and the other slices'
/// shares leave it out (#994)
#[test]
fn test_pie_slice_that_is_not_positive_shares_zero() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -4.0] {
        // First, so an infinite value does not make every other share 0
        let chart = PieChart::new()
            .no_legend()
            .slice("N", value)
            .slice("A", 50.0)
            .slice("B", 50.0)
            .labels(PieLabelStyle::Percent);
        let rows = render_rows(&chart, 80, 20);
        let text = rows.concat();
        assert!(!text.contains("NaN"), "{value} {rows:#?}");
        assert!(!text.contains('-'), "{value} {rows:#?}");
        assert_eq!(text.matches("50%").count(), 2, "{value} {rows:#?}");
        // 50%, 50%, 0%
        assert_eq!(text.matches("0%").count(), 3, "{value} {rows:#?}");
    }
}

/// Percent labels are whole shares that sum to 100 (largest remainder), and
/// a slice with a size never reads 0% (#1662)
#[test]
fn test_pie_percent_labels_sum_to_100() {
    // 999 : 1 — the small slice reads 1%, not 0%; its label sits above
    // the pie, centered on the top
    let small = PieChart::new()
        .no_legend()
        .slice("a", 999.0)
        .slice("b", 1.0)
        .labels(PieLabelStyle::Percent);
    let rows = render_rows(&small, 60, 20);
    assert_eq!(rows[0], format!("{}1%{}", " ".repeat(29), " ".repeat(29)));
    assert!(!rows.concat().contains("0%"), "{rows:#?}");
    // With both labels beside the pie: 99% + 1%, not 100% + 1%
    let both = PieChart::new()
        .no_legend()
        .start_angle(0.0)
        .slice("b", 1.0)
        .slice("a", 999.0)
        .labels(PieLabelStyle::Percent);
    let rows = render_rows(&both, 60, 20);
    assert_eq!(&rows[9][..6], "   99%", "{rows:#?}");
    assert!(rows[10].ends_with("█    1%     "), "{rows:#?}");
    // Thirds: 34 + 33 + 33, the first remainder winning the tie. The third
    // slice's label is past the bottom of the area.
    let thirds = PieChart::new()
        .no_legend()
        .slice("a", 1.0)
        .slice("b", 1.0)
        .slice("c", 1.0)
        .labels(PieLabelStyle::LabelPercent);
    let rows = render_rows(&thirds, 60, 20);
    assert!(rows[4].starts_with("  c (33%)        █"), "{rows:#?}");
    assert!(rows[4].ends_with("█      a (34%)   "), "{rows:#?}");
    assert_eq!(rows[4].matches('%').count(), 2, "{rows:#?}");
    // A lone slice is 100%, and an empty one beside it 0%: z's label on
    // the right of the center row, a's on the left
    let whole = PieChart::new()
        .no_legend()
        .start_angle(0.0)
        .slice("z", 0.0)
        .slice("a", 5.0)
        .labels(PieLabelStyle::Percent);
    let rows = render_rows(&whole, 60, 20);
    let words: Vec<&str> = rows[10]
        .split([' ', '█'])
        .filter(|w| !w.is_empty())
        .collect();
    assert_eq!(words, ["100%", "0%"], "{rows:#?}");
}
