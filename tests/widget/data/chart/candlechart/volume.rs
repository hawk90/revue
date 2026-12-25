//! CandleChart volume tests: separator and bars, missing and zero volume

use super::super::render_rows;
use super::sample_data_with_volume;
use revue::style::Color;
use revue::widget::theme::SEPARATOR_COLOR;
use revue::widget::{Candle, CandleChart};

#[test]
fn test_chart_show_volume_builder() {
    // Off by default: nothing below the 15 chart rows
    let rows = render_rows(&CandleChart::new(sample_data_with_volume()), 80, 30);
    assert!(rows[15..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");

    // A separator, then 4 rows of bars; the largest volume fills all 4
    let chart = CandleChart::new(sample_data_with_volume()).show_volume(true);
    let rows = render_rows(&chart, 80, 30);
    assert_eq!(rows[15].trim(), "─────");
    assert!(rows[16..20].iter().all(|r| r.contains('█')), "{rows:#?}");
    assert!(rows[20..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

#[test]
fn test_volume_without_data() {
    let data = vec![
        Candle::with_volume(100.0, 110.0, 95.0, 105.0, 1000.0),
        Candle::new(103.0, 108.0, 102.0, 107.0), // no volume
        Candle::with_volume(107.0, 112.0, 106.0, 110.0, 2000.0),
    ];
    let chart = CandleChart::new(data).show_volume(true);

    // Volume bars sit under the candles, right of the price labels (six
    // columns and a gap column): the candle without volume has none, the
    // others are half and full height
    let rows = render_rows(&chart, 80, 30);
    let bars: Vec<String> = rows[16..20]
        .iter()
        .map(|r| r.chars().skip(7).take(3).collect())
        .collect();
    assert_eq!(bars, ["  █", "  █", "█ █", "█ █"]);
}

#[test]
fn test_zero_volume() {
    let data = vec![
        Candle::with_volume(100.0, 110.0, 95.0, 105.0, 0.0),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, 0.0),
    ];
    let chart = CandleChart::new(data).show_volume(true);

    // No volume to draw: no separator and no bars
    let rows = render_rows(&chart, 80, 30);
    assert!(rows[15..].iter().all(|r| r.trim().is_empty()), "{rows:#?}");
}

/// The volume bars were indented past the axis, the separator was not
/// (#990): both start at the first candle column
#[test]
fn the_volume_separator_starts_at_the_candles() {
    let data = vec![
        Candle::with_volume(100.0, 105.0, 98.0, 103.0, 1000.0),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, 1500.0),
    ];
    let chart = CandleChart::new(data).height(5).show_volume(true);
    let buffer = super::super::render(&chart, 30, 11);
    let rows: Vec<String> = super::super::rows(&buffer)
        .iter()
        .map(|r| r.trim_end().to_string())
        .collect();
    // The price labels are six columns wide: candles from column 7
    assert_eq!(rows[5], "       ──");
    assert_eq!(
        rows[6..10],
        ["        █", "        █", "       ██", "       ██"]
    );
    assert!(rows[10].is_empty());
    assert_eq!(buffer.get(7, 5).unwrap().fg, Some(SEPARATOR_COLOR));
    assert_eq!(buffer.get(8, 6).unwrap().fg, Some(Color::rgb(0, 100, 0)));
}

/// A NaN, infinite or negative volume has no bar and does not scale the
/// others
#[test]
fn non_finite_volumes_have_no_bar() {
    let data = vec![
        Candle::with_volume(100.0, 105.0, 98.0, 103.0, f64::INFINITY),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, 1000.0),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, f64::NAN),
        Candle::with_volume(103.0, 108.0, 102.0, 107.0, -5.0),
    ];
    let chart = CandleChart::new(data).height(5).show_volume(true);
    let rows = render_rows(&chart, 30, 11);
    let bars: Vec<String> = rows[6..10]
        .iter()
        .map(|r| r.chars().skip(7).take(4).collect())
        .collect();
    assert_eq!(bars, [" █  ", " █  ", " █  ", " █  "]);
}
