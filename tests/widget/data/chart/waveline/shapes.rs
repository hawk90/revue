//! Waveline style tests: line, dots, smooth, filled, mirrored and bars

use super::super::{count_char, render, render_rows};
use super::{dot_rows, sym};
use proptest::prelude::*;
use revue::render::{Buffer, Modifier};
use revue::style::Color;
use revue::widget::data::chart::{waveline, WaveStyle};

#[test]
fn test_waveline_line() {
    let buffer = render(&waveline(vec![-1.0, 0.0, 1.0]), 3, 5);
    assert_eq!(dot_rows(&buffer), vec![Some(4), Some(2), Some(0)]);
    assert_eq!(count_char(&buffer, '●'), 3);
    assert_eq!(buffer.get(0, 4).unwrap().fg, Some(Color::CYAN));
}

#[test]
fn test_style_dots_and_smooth() {
    let data = vec![-1.0, 0.0, 1.0];
    let dots = render(&waveline(data.clone()).style(WaveStyle::Dots), 3, 5);
    assert_eq!(sym(&dots, 0, 4), '⣿');
    assert_eq!(sym(&dots, 1, 2), '⣿');
    assert_eq!(sym(&dots, 2, 0), '⣿');
    assert_eq!(count_char(&dots, '●'), 0);

    // Smooth draws like Line (smoothing comes from the interpolation)
    assert_eq!(
        render_rows(&waveline(data.clone()).style(WaveStyle::Smooth), 3, 5),
        render_rows(&waveline(data), 3, 5)
    );
}

#[test]
fn test_style_filled() {
    // Positive: from the value down to the baseline row
    let up = render_rows(&waveline(vec![1.0]).style(WaveStyle::Filled), 2, 5);
    assert_eq!(up, vec!["██", "▓▓", "▓▓", "  ", "  "]);
    // Negative: from the baseline row down to the value
    let down = render_rows(&waveline(vec![-1.0]).style(WaveStyle::Filled), 2, 5);
    assert_eq!(down, vec!["  ", "  ", "▓▓", "▓▓", "██"]);
}

#[test]
fn test_style_mirrored() {
    let full = render_rows(&waveline(vec![1.0]).style(WaveStyle::Mirrored), 2, 5);
    assert_eq!(full, vec!["▀▀", "██", "██", "██", "▄▄"]);
    // Uses the magnitude
    let negative = render_rows(&waveline(vec![-1.0]).style(WaveStyle::Mirrored), 2, 5);
    assert_eq!(negative, full);
    // Zero is a single cell on the center row
    let zero = render_rows(&waveline(vec![0.0]).style(WaveStyle::Mirrored), 2, 5);
    assert_eq!(zero, vec!["  ", "  ", "▄▄", "  ", "  "]);
}

#[test]
fn test_style_bars() {
    // Baseline at the bottom: a 0.5 bar covers rows 2..4 of 5
    let wave = waveline(vec![0.5]).style(WaveStyle::Bars).baseline(0.0);
    let buffer = render(&wave, 2, 5);
    let column: Vec<char> = (0..5).map(|y| sym(&buffer, 0, y)).collect();
    assert_eq!(&column[..2], &[' ', ' ']);
    assert_ne!(column[2], ' ');
    assert_eq!(&column[3..], &['█', '█']);
}

/// How many eighths of a column a Bars chart fills: a full block is 8, a
/// tip glyph its eighths, a blank 0
fn bar_eighths(rows: &[String]) -> usize {
    let blocks = " ▁▂▃▄▅▆▇█";
    rows.iter()
        .map(|r| blocks.chars().position(|c| r.starts_with(c)).unwrap())
        .sum()
}

/// How many eighths of column 0 a bar below the baseline fills: a reversed
/// tip glyph fills the eighths its glyph leaves
fn hanging_eighths(buffer: &Buffer) -> usize {
    let blocks = " ▁▂▃▄▅▆▇█";
    (0..buffer.height())
        .map(|y| {
            let cell = buffer.get(0, y).unwrap();
            let level = blocks.chars().position(|c| c == cell.symbol).unwrap();
            if cell.modifier.contains(Modifier::REVERSE) {
                8 - level
            } else {
                level
            }
        })
        .sum()
}

/// A tip below the baseline hangs from the top of its row: the lower block
/// of the eighths it leaves, with fg and bg swapped, so the bar's color
/// fills the row's top
#[test]
fn hanging_tips() {
    let bg = Color::rgb(10, 20, 30);
    let wave = |v: f64| {
        waveline(vec![v])
            .style(WaveStyle::Bars)
            .baseline(1.0)
            .bg(bg)
    };
    // -0.6 in 2x5: rows 0 and 1 full, row 2 covered 0.4 (3 eighths)
    let buffer = render(&wave(-0.6), 2, 5);
    for x in 0..2 {
        for y in 0..2 {
            let cell = buffer.get(x, y).unwrap();
            assert_eq!(cell.symbol, '█', "({x}, {y})");
            assert!(!cell.modifier.contains(Modifier::REVERSE), "({x}, {y})");
        }
        let tip = buffer.get(x, 2).unwrap();
        assert_eq!(tip.symbol, '▅', "{x}");
        assert!(tip.modifier.contains(Modifier::REVERSE), "{x}");
        assert_eq!(tip.bg, Some(bg), "{x}");
        assert_eq!(tip.fg, buffer.get(x, 0).unwrap().fg, "{x}");
        for y in 3..5 {
            assert_eq!(buffer.get(x, y).unwrap().symbol, ' ', "({x}, {y})");
        }
    }
    // A tip that fills its row is a plain full block: -0.74 covers 0.96
    // of row 2
    let buffer = render(&wave(-0.74), 2, 5);
    let tip = buffer.get(0, 2).unwrap();
    assert_eq!(
        (tip.symbol, tip.modifier.contains(Modifier::REVERSE)),
        ('█', false)
    );
    // Just below the baseline: the top eighth of the baseline row
    let buffer = render(&wave(-0.01), 2, 5);
    let tip = buffer.get(0, 0).unwrap();
    assert_eq!(
        (tip.symbol, tip.modifier.contains(Modifier::REVERSE)),
        ('▇', true)
    );
    // Above the baseline nothing is reversed
    let wave = waveline(vec![0.6]).style(WaveStyle::Bars).baseline(0.0);
    let buffer = render(&wave, 2, 5);
    assert!((0..5).all(|y| !buffer
        .get(0, y)
        .unwrap()
        .modifier
        .contains(Modifier::REVERSE)));
}

/// The tip glyph is the part of the tip row the value reaches, so a bar
/// grows with its value, at every height and baseline (#1675)
#[test]
fn bar_tip_grows_with_the_value() {
    let bars = |v: f64, baseline: f64, h: u16| {
        render_rows(
            &waveline(vec![v]).style(WaveStyle::Bars).baseline(baseline),
            2,
            h,
        )
    };
    // 0.6 reaches 0.4 into row 1 (rows from the top at 4 * (1 - v)): ▃;
    // 0.75 fills row 1
    assert_eq!(bars(0.6, 0.0, 5), ["  ", "▃▃", "██", "██", "██"]);
    assert_eq!(bars(0.75, 0.0, 5), ["  ", "██", "██", "██", "██"]);
    assert_eq!(bars(0.7, 0.0, 5), ["  ", "▆▆", "██", "██", "██"]);
    // Zero does not leave the baseline row: the smallest glyph
    assert_eq!(bars(0.0, 0.0, 5), ["  ", "  ", "  ", "  ", "▁▁"]);
    // Below a baseline on the top row, -0.6 reaches 0.4 into row 2: its
    // top 3 eighths, drawn reversed (hanging_tips)
    assert_eq!(bars(-0.6, 1.0, 5), ["██", "██", "▅▅", "  ", "  "]);
    for h in [3u16, 5, 8, 13] {
        let mut last = 0;
        for i in 0..=200 {
            let v = f64::from(i) / 200.0;
            let rows = bars(v, 0.0, h);
            let level = bar_eighths(&rows);
            assert!(level >= last, "h={h} v={v}: {rows:?}");
            last = level;
        }
        // Below the baseline: the bar hangs from the top row, deeper for a
        // value further below it
        let mut last = 0;
        for i in 0..=200 {
            let v = -f64::from(i) / 200.0;
            let wave = waveline(vec![v]).style(WaveStyle::Bars).baseline(1.0);
            let level = hanging_eighths(&render(&wave, 2, h));
            assert!(level >= last, "h={h} v={v}: {level}");
            last = level;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// For any finite data, every style draws inside the area below the
    /// label row.
    #[test]
    fn test_waveline_stays_below_the_label(
        data in prop::collection::vec(-10f64..10.0, 1..60),
        style in 0usize..5,
        baseline in 0.0f64..1.0,
        w in 2u16..40,
        h in 2u16..12,
    ) {
        let style = [WaveStyle::Line, WaveStyle::Filled, WaveStyle::Mirrored, WaveStyle::Bars, WaveStyle::Dots][style];
        let wave = waveline(data).style(style).baseline(baseline).label("L");
        let buffer = render(&wave, w, h);
        // Row 0 holds only the label
        let top: String = (0..w).map(|x| sym(&buffer, x, 0)).collect();
        prop_assert_eq!(top.trim_end(), "L");
    }
}
