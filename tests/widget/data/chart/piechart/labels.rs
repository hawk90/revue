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
    // Values as they are, formatted together (#1690)
    let value = &text(PieLabelStyle::Value)[10];
    assert_eq!(value.matches("50").count(), 2, "{value}");
    assert!(!value.contains("50."), "{value}");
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
    // the pie, ending at the top just left of the center, and the pie is
    // sized so it is inside the area (#1689)
    let small = PieChart::new()
        .no_legend()
        .slice("a", 999.0)
        .slice("b", 1.0)
        .labels(PieLabelStyle::Percent);
    let rows = render_rows(&small, 60, 20);
    assert_eq!(rows[1], format!("{}1%{}", " ".repeat(27), " ".repeat(31)));
    assert_eq!(rows[18], format!("{}99%{}", " ".repeat(30), " ".repeat(27)));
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
    // Thirds: 34 + 33 + 33, the first remainder winning the tie. The
    // second slice's label is below the pie, inside the area (#1689).
    let thirds = PieChart::new()
        .no_legend()
        .slice("a", 1.0)
        .slice("b", 1.0)
        .slice("c", 1.0)
        .labels(PieLabelStyle::LabelPercent);
    let rows = render_rows(&thirds, 60, 20);
    assert!(rows[5].starts_with("        c (33%)       █"), "{rows:#?}");
    assert!(rows[5].ends_with("█     a (34%)         "), "{rows:#?}");
    assert_eq!(rows[5].matches('%').count(), 2, "{rows:#?}");
    assert_eq!(
        rows[18],
        format!("{}b (33%){}", " ".repeat(30), " ".repeat(23))
    );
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

/// Every label is drawn inside the area, clear of the other labels, the
/// legend and the pie: the pie is sized to leave room for them, and a
/// label that still has none moves to the nearest free row (#1689)
#[test]
fn test_every_pie_label_is_drawn() {
    use super::super::assert_same_when_offset;
    use revue::widget::data::chart::pie_chart;
    // The issue's chart: b's label is below the pie, not past the area
    let pie = pie_chart()
        .slice("a", 1.0)
        .slice("b", 1.0)
        .slice("c", 1.0)
        .labels(PieLabelStyle::LabelPercent);
    let rows = render_rows(&pie, 60, 20);
    assert_eq!(
        rows[5], "        c (33%)       █████████████████     a (34%)   └───┘ ",
        "{rows:#?}"
    );
    assert_eq!(
        rows[18],
        format!("{}b (33%){}", " ".repeat(30), " ".repeat(23))
    );
    assert_same_when_offset(pie, 60, 20);

    // Twelve slices beside the legend: each label once and whole, and the
    // legend's rows untouched
    let many = pie_chart()
        .slices((0..12).map(|i| (format!("s{i}"), 1.0)))
        .labels(PieLabelStyle::LabelPercent);
    let rows = render_rows(&many, 60, 20);
    let text = rows.concat();
    for i in 0..12 {
        let share = if i < 4 { 9 } else { 8 };
        assert_eq!(
            text.matches(&format!("s{i} ({share}%)")).count(),
            1,
            "s{i}: {rows:#?}"
        );
    }
    assert_eq!(text.matches('%').count(), 12, "{rows:#?}");
    for (row, name) in (2..14).zip(0..12) {
        let entry = format!("│■ {:<3}│ ", format!("s{name}"));
        assert!(rows[row].ends_with(&entry), "row {row}: {rows:#?}");
    }
    assert_same_when_offset(many, 60, 20);

    // Too narrow for labels beside the pie: they move below it, clear of
    // the legend
    let narrow = PieChart::new()
        .slice("Alpha", 1.0)
        .slice("Beta", 1.0)
        .slice("Gamma", 1.0)
        .labels(PieLabelStyle::LabelPercent);
    let rows = render_rows(&narrow, 24, 10);
    assert_eq!(rows[4], "Gamma (33%)   │■ Gamma│ ", "{rows:#?}");
    assert_eq!(rows[6], "             Alpha (34%)", "{rows:#?}");
    assert_eq!(rows[7], "            Beta (33%)  ", "{rows:#?}");
}

/// A name wider than the area is cut with `…`, a wide glyph on a cell
/// boundary (#1689)
#[test]
fn test_pie_label_wider_than_the_area() {
    let pie = PieChart::new()
        .no_legend()
        .slice("한글한글한글한글", 1.0)
        .slice("b", 3.0)
        .labels(PieLabelStyle::Label);
    let buffer = super::super::render(&pie, 14, 8);
    let symbols: Vec<char> = (0..14).map(|x| buffer.get(x, 3).unwrap().symbol).collect();
    let mut want = vec![' '];
    for ch in "한글한글한글".chars() {
        want.extend([ch, '\0']);
    }
    want.push('…');
    assert_eq!(symbols, want);
    assert!(buffer.get(2, 3).unwrap().is_continuation());
}

/// Value labels are the slices' values formatted together, as they are
/// (#1690)
#[test]
fn test_pie_value_labels_are_formatted_together() {
    use revue::widget::data::chart::pie_chart;
    let pie = pie_chart()
        .slice("a", 1_234_567.0)
        .slice("b", 0.04)
        .labels(PieLabelStyle::Value);
    let rows = render_rows(&pie, 40, 12);
    assert_eq!(
        rows[1],
        format!("{}0.04{}┌───┐ ", " ".repeat(15), " ".repeat(15))
    );
    assert_eq!(
        rows[10],
        format!("{}1234567.00{}", " ".repeat(20), " ".repeat(10))
    );
}

/// An exploded slice's label moves out with the slice: every label is
/// shown whole, with a free cell between it and any slice cell, however
/// far the slice is pulled out (#1689)
#[test]
fn an_exploded_slice_keeps_its_label_clear() {
    for distance in [0.15, 0.3, 0.5] {
        for index in 0..3 {
            let chart = PieChart::new()
                .slice("A", 50.0)
                .slice("B", 30.0)
                .slice("C", 20.0)
                .labels(PieLabelStyle::Percent)
                .explode(index)
                .explode_distance(distance)
                .no_legend();
            for (w, h) in [(40u16, 20u16), (60, 20), (40, 30)] {
                let rows = super::super::render_rows(&chart, w, h);
                let case = format!("explode {index} by {distance} in {w}x{h}: {rows:#?}");
                for label in ["50%", "30%", "20%"] {
                    let (y, row) = rows
                        .iter()
                        .enumerate()
                        .find(|(_, r)| r.contains(label))
                        .unwrap_or_else(|| panic!("{label} missing, {case}"));
                    let chars: Vec<char> = row.chars().collect();
                    let start = row[..row.find(label).unwrap()].chars().count();
                    let end = start + label.len();
                    let before = start.checked_sub(1).map(|x| chars[x]);
                    let after = chars.get(end).copied();
                    assert_ne!(before, Some('█'), "{label} on row {y}, {case}");
                    assert_ne!(after, Some('█'), "{label} on row {y}, {case}");
                }
            }
        }
    }
}
