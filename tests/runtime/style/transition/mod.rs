//! Transition tests

use revue::style::{
    lerp_f32, lerp_u8, ActiveTransition, Easing, Transition, TransitionManager, Transitions,
};
use std::time::Duration;

/// CSS `ease-in` and `ease-out`
const EASE_IN: Easing = Easing::CubicBezier(0.42, 0.0, 1.0, 1.0);
const EASE_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.58, 1.0);

#[test]
fn test_transition_easing_linear() {
    assert_eq!(Easing::Linear.apply(0.0), 0.0);
    assert_eq!(Easing::Linear.apply(0.5), 0.5);
    assert_eq!(Easing::Linear.apply(1.0), 1.0);
}

/// The quadratic variants (not the CSS keywords, which parse to curves)
#[test]
fn test_transition_easing_ease_in_and_out_are_quadratic() {
    for (t, ease_in, ease_out) in [(0.0, 0.0, 0.0), (0.5, 0.25, 0.75), (1.0, 1.0, 1.0)] {
        assert_eq!(Easing::EaseIn.apply(t), ease_in, "ease-in({t})");
        assert_eq!(Easing::EaseOut.apply(t), ease_out, "ease-out({t})");
    }
}

#[test]
fn test_transition_easing_parse() {
    assert_eq!(Easing::parse("linear"), Some(Easing::Linear));
    // The CSS curves, not the quadratic variants of the same name
    assert_eq!(Easing::parse("ease-in"), Some(EASE_IN));
    assert_eq!(Easing::parse("ease-out"), Some(EASE_OUT));
    assert_eq!(
        Easing::parse("ease-in-out"),
        Some(Easing::CubicBezier(0.42, 0.0, 0.58, 1.0))
    );
}

#[test]
fn test_transition_parse() {
    let t = Transition::parse("opacity 0.3s ease-in").unwrap();
    assert_eq!(t.property, "opacity");
    assert_eq!(t.duration, Duration::from_millis(300));
    assert_eq!(t.easing, EASE_IN);
}

#[test]
fn test_transition_parse_with_delay() {
    let t = Transition::parse("transform 0.5s 0.1s ease-out").unwrap();
    assert_eq!(t.property, "transform");
    assert_eq!(t.duration, Duration::from_millis(500));
    assert_eq!(t.delay, Duration::from_millis(100));
    assert_eq!(t.easing, EASE_OUT);
}

/// The second time is the delay even when the first equals the 300ms default
#[test]
fn test_transition_parse_delay_after_default_duration() {
    let t = Transition::parse("opacity 0.3s 0.1s").unwrap();
    assert_eq!(t.duration, Duration::from_millis(300));
    assert_eq!(t.delay, Duration::from_millis(100));

    let t = Transition::parse("opacity ease-in 300ms 50ms").unwrap();
    assert_eq!(t.duration, Duration::from_millis(300));
    assert_eq!(t.delay, Duration::from_millis(50));
    assert_eq!(t.easing, EASE_IN);

    let t = Transition::parse("opacity ease-in 0.5s 0.2s").unwrap();
    assert_eq!(t.duration, Duration::from_millis(500));
    assert_eq!(t.delay, Duration::from_millis(200));
}

#[test]
fn test_transitions_parse() {
    let ts = Transitions::parse("opacity 0.3s, background 0.5s ease-out");
    assert_eq!(ts.items.len(), 2);
    assert!(ts.has("opacity"));
    assert!(ts.has("background"));
}

#[test]
fn test_active_transition() {
    let t = Transition::new("opacity", Duration::from_secs(1));
    let mut active = ActiveTransition::new("opacity", 0.0, 1.0, &t);
    // No delay: started at once
    assert!(active.started);
    assert_eq!(active.current(), 0.0);
    assert!(!active.is_complete());

    // Transition::new eases in and out: 2t^2 at a quarter of the time
    active.update(Duration::from_millis(250));
    assert!((active.current() - 0.125).abs() < 1e-6);

    active.update(Duration::from_millis(750));
    assert_eq!(active.current(), 1.0);
    assert!(active.is_complete());
}

#[test]
fn test_transition_manager() {
    let mut manager = TransitionManager::new();
    assert!(!manager.has_active());
    let t = Transition::new("opacity", Duration::from_secs(1));

    manager.start("opacity", 0.0, 1.0, &t);
    assert!(manager.has_active());

    // Just short of the end it still runs
    manager.update(Duration::from_millis(999));
    assert!(manager.has_active());
    manager.update(Duration::from_millis(1));
    assert!(!manager.has_active());
    assert_eq!(manager.get("opacity"), None);

    manager.start("opacity", 0.0, 1.0, &t);
    manager.clear();
    assert!(!manager.has_active());
}

#[test]
fn test_lerp() {
    assert_eq!(lerp_u8(0, 100, 0.5), 50);
    assert_eq!(lerp_f32(0.0, 1.0, 0.5), 0.5);
    // From a nonzero start, both ways
    assert_eq!(lerp_u8(100, 200, 0.25), 125);
    assert_eq!(lerp_u8(200, 100, 0.25), 175);
    assert_eq!(lerp_f32(10.0, 20.0, 0.25), 12.5);
    assert_eq!(lerp_f32(20.0, 10.0, 0.25), 17.5);
    // u8 rounds half away from zero, and reaches both ends
    assert_eq!(lerp_u8(0, 255, 0.5), 128);
    assert_eq!(lerp_u8(0, 255, 0.0), 0);
    assert_eq!(lerp_u8(0, 255, 1.0), 255);
}

#[test]
fn test_node_aware_transition() {
    let mut manager = TransitionManager::new();
    let t = Transition::new("opacity", Duration::from_secs(1));

    manager.start_for_node("btn1", "opacity", 0.0, 1.0, &t);

    assert!(manager.has_active());
    assert!(manager.node_has_active("btn1"));
    assert!(!manager.node_has_active("btn2"));

    let active_ids: Vec<&str> = manager.active_node_ids().collect();
    assert_eq!(active_ids, vec!["btn1"]);
}

#[test]
fn test_node_transition_update() {
    let mut manager = TransitionManager::new();
    let t = Transition::new("opacity", Duration::from_secs(1));

    manager.start_for_node("btn1", "opacity", 0.0, 1.0, &t);

    manager.update_nodes(Duration::from_millis(250));

    // Ease-in-out: 2t^2 at a quarter of the time
    let value = manager.get_for_node("btn1", "opacity").unwrap();
    assert!((value - 0.125).abs() < 1e-6, "{value}");
    assert_eq!(manager.get_for_node("btn2", "opacity"), None);
    assert_eq!(manager.get_for_node("btn1", "scale"), None);

    manager.update_nodes(Duration::from_millis(750));

    assert!(!manager.node_has_active("btn1"));
    assert!(!manager.has_active());
    assert_eq!(manager.active_node_ids().count(), 0);
}

#[test]
fn test_multiple_node_transitions() {
    let mut manager = TransitionManager::new();
    let t1 = Transition::new("opacity", Duration::from_secs(1));
    let t2 = Transition::new("scale", Duration::from_millis(500));

    manager.start_for_node("btn1", "opacity", 0.0, 1.0, &t1);
    manager.start_for_node("btn1", "scale", 1.0, 1.5, &t2);
    manager.start_for_node("btn2", "opacity", 1.0, 0.0, &t1);

    assert!(manager.node_has_active("btn1"));
    assert!(manager.node_has_active("btn2"));

    manager.update_nodes(Duration::from_millis(250));
    let values = manager.current_values_for_node("btn1");
    assert_eq!(values.len(), 2);
    // 1/4 and 1/2 of their times, eased in and out
    assert!((values["opacity"] - 0.125).abs() < 1e-6);
    assert!((values["scale"] - 1.25).abs() < 1e-6);
    // btn2 runs the other way
    assert!((manager.get_for_node("btn2", "opacity").unwrap() - 0.875).abs() < 1e-6);
    assert!(manager.current_values_for_node("btn3").is_empty());
}

#[test]
fn test_clear_clears_node_transitions() {
    let mut manager = TransitionManager::new();
    let t = Transition::new("opacity", Duration::from_secs(1));

    manager.start_for_node("btn1", "opacity", 0.0, 1.0, &t);
    assert!(manager.has_active());

    manager.clear();

    assert!(!manager.has_active());
    assert!(!manager.node_has_active("btn1"));
}

/// A duration `Duration` cannot hold - negative, NaN, infinite, past
/// `u64::MAX` seconds - is not a duration, like `-1ms` already was. It used to
/// reach `Duration::from_secs_f64`, which panics.
#[test]
fn test_transition_parse_rejects_unrepresentable_seconds() {
    let default = Transition::parse("opacity -1ms").unwrap();
    for value in ["-1s", "NaNs", "infs", "1e400s", "1e30s", "-0.5s"] {
        let t = Transition::parse(&format!("opacity {value}")).unwrap();
        assert_eq!(t.duration, default.duration, "{value}");
        assert_eq!(t.delay, default.delay, "{value}");
    }
    let t = Transition::parse("opacity 0.25s").unwrap();
    assert_eq!(t.duration, std::time::Duration::from_millis(250));
}

#[test]
fn test_easing_parse_cubic_bezier_needs_finite_y() {
    for s in [
        "cubic-bezier(0.1, 0.2, 0.3, inf)",
        "cubic-bezier(0.1, NaN, 0.3, 0.4)",
        "cubic-bezier(0.1, 0.2, 1.5, 0.4)",
        "cubic-bezier(0.1, 0.2, 0.3)",
        "cubic-bezier(0.1, 0.2, 0.3, 0.4",
        // A part that is not a number drops the curve, not just the part
        "cubic-bezier(0.1, foo, 0.2, 0.3, 0.4)",
        "cubic-bezier(0.1, 0.2, 0.3, 0.4, foo)",
        "cubic-bezier(, 0.1, 0.2, 0.3, 0.4)",
    ] {
        assert_eq!(Easing::parse(s), None, "{s}");
    }
    assert_eq!(
        Easing::parse(" Cubic-Bezier(0.1, -2, 0.3, 3) "),
        Some(Easing::CubicBezier(0.1, -2.0, 0.3, 3.0))
    );
}

#[test]
fn test_active_transition_waits_for_its_delay() {
    let t = Transition::new("opacity", Duration::from_millis(100))
        .delay(Duration::from_millis(50))
        .easing(Easing::Linear);
    let mut active = ActiveTransition::new("opacity", 5.0, 15.0, &t);
    assert!(!active.started);
    assert_eq!(active.current(), 5.0);

    active.update(Duration::from_millis(40));
    assert!(!active.started);
    assert_eq!(active.current(), 5.0);
    assert!(!active.is_complete());

    // The time past the delay counts toward the transition
    active.update(Duration::from_millis(30));
    assert!(active.started);
    assert_eq!(active.elapsed, Duration::from_millis(20));
    assert!((active.current() - 7.0).abs() < 1e-4);
    assert!(!active.is_complete());

    active.update(Duration::from_millis(80));
    assert_eq!(active.current(), 15.0);
    assert!(active.is_complete());
}

#[test]
fn test_active_transition_with_zero_duration_is_at_its_end() {
    let t = Transition::new("opacity", Duration::ZERO);
    let active = ActiveTransition::new("opacity", 0.0, 10.0, &t);
    assert_eq!(active.current(), 10.0);
    assert!(active.is_complete());
}

#[test]
fn test_easing_parse_names_and_ease_in_out_halves() {
    assert_eq!(
        Easing::parse("ease"),
        Some(Easing::CubicBezier(0.25, 0.1, 0.25, 1.0))
    );
    assert_eq!(Easing::parse(" Ease-In "), Some(EASE_IN));
    assert_eq!(Easing::parse("cubic"), None);
    // ease-in-out: 2t^2 up to the middle, then the mirror image
    for (t, want) in [(0.25, 0.125), (0.5, 0.5), (0.75, 0.875)] {
        let got = Easing::EaseInOut.apply(t);
        assert!((got - want).abs() < 1e-6, "ease-in-out({t}) = {got}");
    }
}

#[test]
fn test_transitions_find_only_what_they_hold() {
    let empty = Transitions::new();
    assert!(empty.is_empty());
    assert!(!empty.has("opacity"));

    let t = Transitions::new().with(Transition::new("opacity", Duration::from_millis(300)));
    assert!(!t.is_empty());
    assert!(t.has("opacity"));
    assert!(!t.has("color"));
    assert_eq!(
        t.get("opacity").unwrap().duration,
        Duration::from_millis(300)
    );
}

#[test]
fn test_manager_runs_each_property_from_its_own_start() {
    let linear = |p: &str| Transition::new(p, Duration::from_secs(1)).easing(Easing::Linear);
    let mut manager = TransitionManager::new();
    manager.start("opacity", 0.2, 0.6, &linear("opacity"));
    manager.start("x", 10.0, 20.0, &linear("x"));
    manager.update(Duration::from_millis(250));
    assert!((manager.get("opacity").unwrap() - 0.3).abs() < 1e-5);
    assert!((manager.get("x").unwrap() - 12.5).abs() < 1e-5);
    assert_eq!(manager.get("color"), None);

    // Starting a property again replaces only its own transition
    manager.start("x", 50.0, 40.0, &linear("x"));
    manager.update(Duration::from_millis(500));
    assert!((manager.get("x").unwrap() - 45.0).abs() < 1e-5);
    assert!((manager.get("opacity").unwrap() - 0.5).abs() < 1e-5);
    assert_eq!(manager.active_properties().count(), 2);
    let values = manager.current_values();
    assert_eq!(values.len(), 2);
    assert!((values["opacity"] - 0.5).abs() < 1e-5);
    assert!((values["x"] - 45.0).abs() < 1e-5);
}

#[test]
fn test_transition_parse_of_nothing_is_none() {
    assert!(Transition::parse("").is_none());
    assert!(Transition::parse("   ").is_none());
    assert!(Transitions::parse(" , ").is_empty());
}
