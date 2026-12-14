//! `ClickDetector`: counting clicks by time and distance, on the mock clock

use revue::event::{ClickDetector, ClickType};
use revue::testing::MockTime;
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn a_click_within_the_max_distance_on_each_axis_still_doubles() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::with_max_distance(2);
    d.handle_click(10, 10);
    assert_eq!(d.handle_click(12, 8), Some(ClickType::Double));
}

#[test]
fn a_click_too_far_on_one_axis_only_starts_over() {
    let time = MockTime::new();
    let _clock = time.install();
    for (x, y) in [(13, 10), (10, 13), (7, 10), (10, 7)] {
        let mut d = ClickDetector::with_max_distance(2);
        d.handle_click(10, 10);
        assert_eq!(d.handle_click(x, y), None, "({x}, {y})");
        assert_eq!(d.click_count(), 1, "({x}, {y})");
    }
}

#[test]
fn a_set_max_distance_takes_over_from_the_default() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::new();
    d.set_max_distance(10);
    d.handle_click(0, 0);
    assert_eq!(d.handle_click(10, 0), Some(ClickType::Double));

    let mut d = ClickDetector::new();
    d.set_max_distance(1);
    d.handle_click(0, 0);
    assert_eq!(d.handle_click(2, 0), None);
}

#[test]
fn a_set_threshold_takes_over_from_the_default() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::new();
    d.set_threshold(ms(50));
    d.handle_click(0, 0);
    time.advance_ms(51);
    assert_eq!(d.handle_click(0, 0), None);
    assert_eq!(d.click_count(), 1);
}

#[test]
fn the_time_left_counts_down_from_the_first_click() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::with_threshold(ms(100));
    assert_eq!(d.time_until_timeout(), None, "no click yet");

    d.handle_click(0, 0);
    assert_eq!(d.time_until_timeout(), Some(ms(100)));
    time.advance_ms(30);
    assert_eq!(d.time_until_timeout(), Some(ms(70)));
    time.advance_ms(69);
    assert_eq!(d.time_until_timeout(), Some(ms(1)));
    time.advance_ms(1);
    assert_eq!(d.time_until_timeout(), None, "the wait is over");
}

#[test]
fn after_a_double_click_nothing_is_waited_for() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::with_threshold(ms(100));
    d.handle_click(0, 0);
    time.advance_ms(10);
    assert_eq!(d.handle_click(0, 0), Some(ClickType::Double));
    assert_eq!(d.time_until_timeout(), None);
    assert_eq!(d.check_timeout(), None);
}

/// Distances are measured without overflow at both ends of the `u16` range.
#[test]
fn clicks_at_the_edges_of_the_coordinate_range() {
    let time = MockTime::new();
    let _clock = time.install();

    let mut d = ClickDetector::new();
    d.handle_click(0, 0);
    assert_eq!(d.handle_click(u16::MAX, u16::MAX), None);
    assert_eq!(d.click_count(), 1);

    let mut d = ClickDetector::new();
    d.handle_click(u16::MAX, u16::MAX);
    assert_eq!(
        d.handle_click(u16::MAX - 5, u16::MAX),
        Some(ClickType::Double)
    );

    let mut d = ClickDetector::with_max_distance(u16::MAX);
    d.handle_click(0, u16::MAX);
    assert_eq!(d.handle_click(u16::MAX, 0), Some(ClickType::Double));
}

/// A max distance of 0 doubles only on the same cell.
#[test]
fn a_zero_max_distance_doubles_on_the_same_cell_only() {
    let time = MockTime::new();
    let _clock = time.install();

    let mut d = ClickDetector::with_max_distance(0);
    d.handle_click(4, 4);
    assert_eq!(d.handle_click(4, 4), Some(ClickType::Double));

    for (x, y) in [(5, 4), (4, 5), (3, 4), (4, 3)] {
        let mut d = ClickDetector::with_max_distance(0);
        d.handle_click(4, 4);
        assert_eq!(d.handle_click(x, y), None, "({x}, {y})");
    }
}

/// The distance is from the last click, not the first: a drifting series of
/// clicks each within reach of the one before still counts up.
#[test]
fn the_distance_is_from_the_previous_click() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut d = ClickDetector::with_max_distance(2);
    d.handle_click(0, 0);
    assert_eq!(d.handle_click(2, 0), Some(ClickType::Double));
    assert_eq!(d.handle_click(4, 0), Some(ClickType::Triple));
}

/// At exactly the threshold the window has closed, for all three checks:
/// nothing is left to wait for, the single click is out, and a click there
/// starts a new sequence (#1963).
#[test]
fn at_exactly_the_threshold_the_window_has_closed() {
    let time = MockTime::new();
    let _clock = time.install();

    let mut d = ClickDetector::with_threshold(ms(100));
    d.handle_click(0, 0);
    time.advance_ms(100);
    assert_eq!(d.time_until_timeout(), None);
    assert_eq!(d.check_timeout(), Some(ClickType::Single));

    let mut d = ClickDetector::with_threshold(ms(100));
    d.handle_click(0, 0);
    time.advance_ms(100);
    assert_eq!(d.handle_click(0, 0), None);
    assert_eq!(d.click_count(), 1);

    // One tick earlier the window is still open
    let mut d = ClickDetector::with_threshold(ms(100));
    d.handle_click(0, 0);
    time.advance_ms(99);
    assert_eq!(d.check_timeout(), None);
    assert_eq!(d.handle_click(0, 0), Some(ClickType::Double));
}
