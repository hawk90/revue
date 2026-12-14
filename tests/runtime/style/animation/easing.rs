//! Easing tests

use proptest::prelude::*;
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
        assert!(easing::spring_out(t) >= -0.5 && easing::spring_out(t) <= 1.7);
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

#[test]
fn spring_out_starts_at_zero_and_ends_at_one() {
    assert_eq!(easing::spring_out(0.0), 0.0);
    assert_eq!(easing::spring_out(1.0), 1.0);
}

/// Just after 0 the spring has barely moved: it leaves 0 with a finite
/// slope (5, bending up to about 12 by t = 0.01) instead of jumping to the
/// overshoot (#1968).
#[test]
fn spring_out_is_continuous_at_both_ends() {
    for eps in [1e-4_f32, 1e-3, 1e-2] {
        let start = easing::spring_out(eps);
        assert!(
            start >= 0.0 && start < 13.0 * eps,
            "spring_out({eps}) = {start}"
        );
        let end = easing::spring_out(1.0 - eps);
        assert!((end - 1.0).abs() < eps, "spring_out(1 - {eps}) = {end}");
    }
}

/// `(1 - e^(-5t)·cos(12πt)) / (1 - e^(-5))`, worked out in f64: the first
/// overshoot peak, the first dip and a point on the settling tail.
#[test]
fn spring_out_overshoots_then_settles() {
    check_curve(
        "spring_out",
        easing::spring_out,
        &[
            (0.25, 1.295232),
            (1.0 / 12.0, 1.670496),
            (1.0 / 6.0, 0.569237),
            (0.5, 0.924142),
            (0.9, 1.015832),
        ],
    );
}

/// An easing and its name
type Named = (&'static str, fn(f32) -> f32);

/// Every built-in easing, so a new one is covered by the properties below.
const ALL_EASINGS: [Named; 11] = [
    ("linear", easing::linear),
    ("ease_in", easing::ease_in),
    ("ease_out", easing::ease_out),
    ("ease_in_out", easing::ease_in_out),
    ("ease_in_cubic", easing::ease_in_cubic),
    ("ease_out_cubic", easing::ease_out_cubic),
    ("ease_in_out_cubic", easing::ease_in_out_cubic),
    ("bounce_out", easing::bounce_out),
    ("elastic_out", easing::elastic_out),
    ("back_out", easing::back_out),
    ("spring_out", easing::spring_out),
];

proptest! {
    /// Each curve is finite and has no jump: a step of `h` moves it by at
    /// most `L·h` (the steepest built-in slope, `spring_out`'s, is about 32) plus a small
    /// allowance for `elastic_out`, whose `t = 1` special case steps by
    /// about 5e-4.
    #[test]
    fn every_easing_is_finite_and_continuous(t in 0.0_f32..=1.0, h in 1e-5_f32..1e-2) {
        // A random `t` is never exactly 0, where the special cases are, so
        // the step from 0 is checked too
        for (t, u) in [(t, (t + h).min(1.0)), (0.0, h)] {
            for (name, f) in ALL_EASINGS {
                let a = f(t);
                let b = f(u);
                prop_assert!(a.is_finite() && b.is_finite(), "{name}({t}) = {a}, {name}({u}) = {b}");
                prop_assert!(
                    (b - a).abs() <= 50.0 * (u - t) + 1e-3,
                    "{name} jumps from {a} at {t} to {b} at {u}"
                );
            }
        }
    }
}
