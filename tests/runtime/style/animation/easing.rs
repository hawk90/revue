//! Easing tests

use revue::style::easing;

#[test]
fn test_easing_linear() {
    assert_eq!(easing::linear(0.0), 0.0);
    assert_eq!(easing::linear(0.5), 0.5);
    assert_eq!(easing::linear(1.0), 1.0);
}

#[test]
fn test_easing_quadratic_curves() {
    check_curve(
        "ease_in",
        easing::ease_in,
        &[(0.0, 0.0), (0.3, 0.09), (0.5, 0.25), (1.0, 1.0)],
    );
    check_curve(
        "ease_out",
        easing::ease_out,
        &[(0.0, 0.0), (0.3, 0.51), (0.5, 0.75), (1.0, 1.0)],
    );
    // 2t^2 up to the middle, then the mirror image
    check_curve(
        "ease_in_out",
        easing::ease_in_out,
        &[
            (0.0, 0.0),
            (0.25, 0.125),
            (0.5, 0.5),
            (0.75, 0.875),
            (1.0, 1.0),
        ],
    );
}

#[test]
fn test_easing_cubic_curves() {
    check_curve(
        "ease_in_cubic",
        easing::ease_in_cubic,
        &[(0.0, 0.0), (0.5, 0.125), (1.0, 1.0)],
    );
    check_curve(
        "ease_out_cubic",
        easing::ease_out_cubic,
        &[(0.0, 0.0), (0.5, 0.875), (1.0, 1.0)],
    );
    // 4t^3 up to the middle, then the mirror image
    check_curve(
        "ease_in_out_cubic",
        easing::ease_in_out_cubic,
        &[
            (0.0, 0.0),
            (0.25, 0.0625),
            (0.5, 0.5),
            (0.75, 0.9375),
            (1.0, 1.0),
        ],
    );
}

#[test]
fn test_easing_bounce_out_ends() {
    assert_eq!(easing::bounce_out(0.0), 0.0);
    assert!((easing::bounce_out(1.0) - 1.0).abs() < 1e-6);
}

#[test]
fn test_easing_elastic_out_ends() {
    assert_eq!(easing::elastic_out(0.0), 0.0);
    assert_eq!(easing::elastic_out(1.0), 1.0);
}

#[test]
fn test_easing_back_out_overshoots_then_ends_at_one() {
    check_curve(
        "back_out",
        easing::back_out,
        &[(0.0, 0.0), (0.5, 1.0876975), (1.0, 1.0)],
    );
}

/// `spring_out` is left out until #1968 makes it a curve that starts at 0
#[test]
fn test_all_easing_bounds() {
    for i in 0..=10 {
        let t = i as f32 / 10.0;
        assert!(easing::linear(t) >= 0.0 && easing::linear(t) <= 1.0);
        assert!(easing::ease_in(t) >= 0.0 && easing::ease_in(t) <= 1.0);
        assert!(easing::ease_out(t) >= 0.0 && easing::ease_out(t) <= 1.0);
        assert!(easing::ease_in_out(t) >= 0.0 && easing::ease_in_out(t) <= 1.0);
        assert!(easing::ease_in_cubic(t) >= 0.0 && easing::ease_in_cubic(t) <= 1.0);
        assert!(easing::ease_out_cubic(t) >= 0.0 && easing::ease_out_cubic(t) <= 1.0);
        assert!(easing::ease_in_out_cubic(t) >= 0.0 && easing::ease_in_out_cubic(t) <= 1.0);
        assert!(easing::bounce_out(t) >= 0.0 && easing::bounce_out(t) <= 1.1);
        assert!(easing::elastic_out(t) >= -0.5 && easing::elastic_out(t) <= 1.5);
        assert!(easing::back_out(t) >= -0.5 && easing::back_out(t) <= 1.5);
    }
}

/// Checks `f` against values worked out by hand (in f64) at points spread
/// over the curve, so each segment and each constant is pinned.
fn check_curve(name: &str, f: fn(f32) -> f32, cases: &[(f32, f32)]) {
    for &(t, want) in cases {
        let got = f(t);
        assert!(
            (got - want).abs() < 1e-4,
            "{name}({t}) = {got}, expected {want}"
        );
    }
}

#[test]
fn bounce_out_follows_each_of_its_four_arcs() {
    check_curve(
        "bounce_out",
        easing::bounce_out,
        &[
            (0.1, 0.075625),  // first arc
            (0.3, 0.680625),  // first arc
            (0.5, 0.765625),  // second arc
            (0.62, 0.792025), // second arc
            (0.8, 0.94),      // third arc
            (0.97, 0.986181), // last arc
        ],
    );
}

#[test]
fn elastic_out_oscillates_with_its_decay_and_period() {
    check_curve(
        "elastic_out",
        easing::elastic_out,
        &[
            (0.1, 1.25),
            (0.3, 0.875),
            (0.5, 1.015625),
            (0.62, 0.987574),
            (0.8, 1.001953),
            (0.97, 0.999874),
        ],
    );
}

/// The curve between the ends is not pinned: it jumps to about 1.7 just
/// after 0 (#1968), and the fix changes every value in between.
#[test]
fn spring_out_starts_at_zero_and_ends_at_one() {
    assert_eq!(easing::spring_out(0.0), 0.0);
    assert_eq!(easing::spring_out(1.0), 1.0);
}
