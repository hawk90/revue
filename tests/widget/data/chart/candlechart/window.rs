//! CandleChart pan and zoom tests: keys, mouse wheel, zoom bounds, following
//! the latest candle (#1258)

use super::super::render_rows;
use super::glyph_columns;
use revue::event::{Key, MouseEvent, MouseEventKind};
use revue::widget::{Candle, CandleChart};

/// `n` candles, candle `i` opening at `i`
fn numbered(n: usize) -> Vec<Candle> {
    (0..n)
        .map(|i| {
            let p = i as f64;
            Candle::new(p, p + 1.0, p - 1.0, p)
        })
        .collect()
}

/// A chart of `n` numbered candles showing `width` of them, which tells
/// its first candle on the crosshair line
fn chart(n: usize, width: usize) -> CandleChart {
    CandleChart::new(numbered(n))
        .width(width)
        .height(3)
        .show_axis(false)
        .precision(0)
        .crosshair(0)
}

/// The first candle shown and how many are shown
fn window(chart: &CandleChart) -> (usize, usize) {
    let rows = render_rows(chart, 80, 5);
    let first = rows
        .iter()
        .find_map(|r| r.strip_prefix("O:"))
        .and_then(|r| r.split_whitespace().next())
        .map(|open| open.parse().unwrap())
        .unwrap_or_else(|| panic!("no crosshair line: {rows:#?}"));
    (first, glyph_columns(&rows[..3]))
}

#[test]
fn keys_pan_by_a_candle_and_by_a_window() {
    let mut chart = chart(10, 4);
    assert_eq!(window(&chart), (0, 4));
    assert!(chart.handle_key(&Key::Right));
    assert_eq!(window(&chart), (1, 4));
    assert!(chart.handle_key(&Key::Left));
    // Not past the first candle
    assert!(!chart.handle_key(&Key::Left));
    assert_eq!(window(&chart), (0, 4));

    assert!(chart.handle_key(&Key::PageDown));
    assert_eq!(window(&chart), (4, 4));
    // The last window is full: candles 6..10
    assert!(chart.handle_key(&Key::PageDown));
    assert_eq!(window(&chart), (6, 4));
    assert!(!chart.handle_key(&Key::PageDown));
    assert!(!chart.handle_key(&Key::Right));
    assert!(chart.handle_key(&Key::PageUp));
    assert_eq!(window(&chart), (2, 4));

    assert!(chart.handle_key(&Key::Home));
    assert_eq!(window(&chart), (0, 4));
    assert!(!chart.handle_key(&Key::Home));
    assert!(chart.handle_key(&Key::End));
    assert_eq!(window(&chart), (6, 4));
    assert!(!chart.handle_key(&Key::End));

    assert!(!chart.handle_key(&Key::Char('x')));
    assert!(!chart.handle_key(&Key::Up));
    assert_eq!(window(&chart), (6, 4));
}

/// A window scrolled past the data by the builder shows "No data"; a key
/// brings it back into range
#[test]
fn a_key_brings_a_window_past_the_data_back() {
    let mut chart = chart(10, 4).scroll(50);
    assert!(render_rows(&chart, 80, 5)[0].starts_with("No data"));
    assert!(chart.handle_key(&Key::Left));
    assert_eq!(window(&chart), (5, 4));
}

#[test]
fn plus_and_minus_zoom_around_the_latest_candle_shown() {
    let mut chart = chart(10, 4);
    chart.handle_key(&Key::End);
    // Fewer candles, the latest (9) staying on the right
    assert!(chart.handle_key(&Key::Char('+')));
    assert_eq!(window(&chart), (7, 3));
    assert!(chart.handle_key(&Key::Char('=')));
    assert_eq!(window(&chart), (8, 2));
    assert!(chart.handle_key(&Key::Char('+')));
    assert_eq!(window(&chart), (9, 1));
    // At least one
    assert!(!chart.handle_key(&Key::Char('+')));
    assert_eq!(window(&chart), (9, 1));

    // More candles, up to all of them
    for _ in 0..9 {
        assert!(chart.handle_key(&Key::Char('-')));
    }
    assert_eq!(window(&chart), (0, 10));
    assert!(!chart.handle_key(&Key::Char('-')));

    // At the start, candle 3 stays the last shown
    let mut chart = super::window::chart(10, 4);
    assert!(chart.handle_key(&Key::Char('+')));
    assert_eq!(window(&chart), (1, 3));
    // Zooming out past the first candle adds candles on the right
    assert!(chart.handle_key(&Key::Char('-')));
    assert!(chart.handle_key(&Key::Char('-')));
    assert_eq!(window(&chart), (0, 5));
}

/// A window wider than the data zooms from the candles it shows
#[test]
fn zoom_counts_the_candles_shown() {
    let mut chart = chart(10, 40);
    assert!(!chart.handle_key(&Key::Char('-')));
    assert!(chart.handle_key(&Key::Char('+')));
    assert_eq!(window(&chart), (1, 9));
    assert!(chart.handle_key(&Key::Char('-')));
    assert_eq!(window(&chart), (0, 10));
}

#[test]
fn the_mouse_wheel_pans_by_a_candle() {
    let mut chart = chart(10, 4);
    let wheel = |kind| MouseEvent::new(0, 0, kind);
    assert!(chart.handle_mouse(&wheel(MouseEventKind::ScrollDown)));
    assert_eq!(window(&chart), (1, 4));
    assert!(chart.handle_mouse(&wheel(MouseEventKind::ScrollRight)));
    assert_eq!(window(&chart), (2, 4));
    assert!(chart.handle_mouse(&wheel(MouseEventKind::ScrollUp)));
    assert!(chart.handle_mouse(&wheel(MouseEventKind::ScrollLeft)));
    assert_eq!(window(&chart), (0, 4));
    assert!(!chart.handle_mouse(&wheel(MouseEventKind::ScrollUp)));
    assert!(!chart.handle_mouse(&wheel(MouseEventKind::Move)));
    assert_eq!(window(&chart), (0, 4));
}

/// While the window shows the latest candle it follows new ones, as a log
/// follows its tail; scrolled back, it stays
#[test]
fn a_window_at_the_latest_candle_follows_pushed_candles() {
    let candle = |p: f64| Candle::new(p, p + 1.0, p - 1.0, p);
    let mut chart = chart(10, 4);
    chart.handle_key(&Key::End);
    chart.push(candle(10.0));
    assert_eq!(window(&chart), (7, 4));

    chart.handle_key(&Key::Home);
    chart.push(candle(11.0));
    assert_eq!(window(&chart), (0, 4));

    // A window not yet full shows the latest candle: it follows once full
    let mut chart = super::window::chart(2, 4);
    for p in 2..6 {
        chart.push(candle(p as f64));
    }
    assert_eq!(window(&chart), (2, 4));
}

#[test]
fn an_empty_chart_has_no_window_to_move() {
    let mut chart = chart(0, 4);
    for key in [
        Key::Left,
        Key::Right,
        Key::Home,
        Key::End,
        Key::Char('+'),
        Key::Char('-'),
    ] {
        assert!(!chart.handle_key(&key), "{key:?}");
    }
    chart.push(Candle::new(1.0, 2.0, 0.0, 1.0));
    assert_eq!(window(&chart), (1, 1));
}
