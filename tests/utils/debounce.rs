//! Debounce and throttle utilities tests

use revue::utils::debounce::{
    debounce_ms, debouncer, throttle, throttle_ms, Debouncer, Edge, Throttle,
};
use std::thread::sleep;
use std::time::Duration;

#[test]
fn test_debouncer_new() {
    let d = Debouncer::new(Duration::from_millis(100));
    assert_eq!(d.delay(), Duration::from_millis(100));
    assert!(!d.is_pending());
}

#[test]
fn test_debouncer_trailing_edge() {
    let mut d = Debouncer::new(Duration::from_millis(50));

    // Trailing edge: the first call only starts the wait
    assert!(!d.call());
    assert!(d.is_pending());

    assert!(!d.is_ready());

    sleep(Duration::from_millis(60));

    assert!(d.is_ready());
    assert!(!d.is_pending());
}

#[test]
fn test_debouncer_leading_edge() {
    let mut d = Debouncer::leading(Duration::from_millis(50));

    // Leading edge: the first call goes at once
    assert!(d.call());
    assert!(!d.is_pending());

    assert!(!d.call());
    assert!(!d.is_pending()); // Leading doesn't have trailing

    sleep(Duration::from_millis(60));
    // Past the window or reset, the next call goes
    d.reset();
    assert!(d.call());
}

#[test]
fn test_debouncer_both_edges() {
    let mut d = Debouncer::both_edges(Duration::from_millis(50));

    // The leading edge goes at once
    assert!(d.call());

    // A second call inside the window waits for the trailing edge
    assert!(!d.call());
    assert!(d.is_pending());

    sleep(Duration::from_millis(60));

    assert!(d.is_ready());
}

#[test]
fn test_debouncer_cancel() {
    let mut d = Debouncer::new(Duration::from_millis(100));

    d.call();
    assert!(d.is_pending());

    d.cancel();
    assert!(!d.is_pending());
    assert!(d.remaining().is_none());
}

#[test]
fn test_debouncer_remaining() {
    let mut d = Debouncer::new(Duration::from_millis(100));

    assert!(d.remaining().is_none());

    d.call();
    let remaining = d.remaining().unwrap();
    assert!(remaining <= Duration::from_millis(100));
    assert!(remaining > Duration::ZERO);
}

#[test]
fn test_throttle_new() {
    let t = Throttle::new(Duration::from_millis(100));
    assert_eq!(t.interval(), Duration::from_millis(100));
    assert!(!t.is_pending());
}

#[test]
fn test_throttle_leading_edge() {
    let mut t = Throttle::new(Duration::from_millis(50));

    assert!(t.call());

    assert!(!t.call());

    sleep(Duration::from_millis(60));

    assert!(t.call());
}

#[test]
fn test_throttle_trailing_edge() {
    let mut t = Throttle::trailing(Duration::from_millis(50));

    // First call should not execute (trailing)
    assert!(!t.call());
    assert!(t.is_pending());

    // Nothing ran yet, so there is no interval to wait out
    assert!(t.is_ready());
    assert!(!t.is_pending());
}

#[test]
fn test_throttle_both_edges() {
    let mut t = Throttle::both_edges(Duration::from_millis(50));

    assert!(t.call());

    assert!(!t.call());
    assert!(t.is_pending());

    sleep(Duration::from_millis(60));

    assert!(t.is_ready());
}

#[test]
fn test_throttle_remaining() {
    let mut t = Throttle::new(Duration::from_millis(100));

    assert_eq!(t.remaining(), Duration::ZERO);

    t.call();
    let remaining = t.remaining();
    assert!(remaining <= Duration::from_millis(100));
}

#[test]
fn test_throttle_reset() {
    let mut t = Throttle::new(Duration::from_millis(100));

    t.call();
    assert!(!t.call()); // Throttled

    t.reset();
    assert!(t.call());
}

#[test]
fn test_helper_functions() {
    let d = debouncer(Duration::from_millis(100));
    assert_eq!(d.delay(), Duration::from_millis(100));

    let d = debounce_ms(200);
    assert_eq!(d.delay(), Duration::from_millis(200));

    let t = throttle(Duration::from_millis(100));
    assert_eq!(t.interval(), Duration::from_millis(100));

    let t = throttle_ms(200);
    assert_eq!(t.interval(), Duration::from_millis(200));
}

#[test]
fn test_debouncer_default() {
    let d = Debouncer::default();
    assert_eq!(d.delay(), Duration::from_millis(300));
}

#[test]
fn test_throttle_default() {
    let t = Throttle::default();
    assert_eq!(t.interval(), Duration::from_millis(100));
}

#[test]
fn test_debouncer_set_delay() {
    let mut d = Debouncer::new(Duration::from_millis(100));
    d.set_delay(Duration::from_millis(200));
    assert_eq!(d.delay(), Duration::from_millis(200));
}

#[test]
fn test_throttle_set_interval() {
    let mut t = Throttle::new(Duration::from_millis(100));
    t.set_interval(Duration::from_millis(200));
    assert_eq!(t.interval(), Duration::from_millis(200));
}

#[test]
fn test_throttle_cancel() {
    let mut t = Throttle::trailing(Duration::from_millis(100));
    t.call();
    assert!(t.is_pending());

    t.cancel();
    assert!(!t.is_pending());
}

#[test]
fn test_edge_enum() {
    assert_eq!(Edge::default(), Edge::Trailing);

    // `with_edge` changes the first call: leading and both go at once, trailing waits
    let mut d_leading = Debouncer::new(Duration::from_millis(100)).with_edge(Edge::Leading);
    assert!(d_leading.call());

    let mut d_trailing = Debouncer::new(Duration::from_millis(100));
    assert!(!d_trailing.call());

    let mut d_both = Debouncer::new(Duration::from_millis(100)).with_edge(Edge::Both);
    assert!(d_both.call());

    let mut t_leading = Throttle::new(Duration::from_millis(100)).with_edge(Edge::Leading);
    assert!(t_leading.call());

    let mut t_both = Throttle::new(Duration::from_millis(100)).with_edge(Edge::Both);
    assert!(t_both.call());
}
