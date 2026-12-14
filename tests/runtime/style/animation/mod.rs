//! Animation tests

mod easing;
mod presets;
mod timing;

use revue::style::{
    Animation, AnimationDirection, AnimationFillMode, AnimationGroup, AnimationState, CssKeyframe,
    GroupMode, KeyframeAnimation, Stagger, Tween,
};
use std::time::Duration;

#[test]
fn test_tween_new_and_default() {
    let tween = Tween::new(5.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.state(), AnimationState::Pending);
    assert_eq!((tween.from, tween.to), (5.0, 100.0));
    assert_eq!(tween.duration, Duration::from_secs(1));
    assert_eq!(tween.delay, Duration::ZERO);
    assert_eq!(tween.repeat, 0);
    assert!(!tween.reverse);

    let tween = Tween::default();
    assert_eq!((tween.from, tween.to), (0.0, 1.0));
    assert_eq!(tween.duration, Duration::from_millis(300));
}

#[test]
fn test_tween_start() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_millis(100));
    tween.start();
    assert_eq!(tween.state(), AnimationState::Running);
    assert!(tween.is_running());
}

#[test]
fn test_tween_pause() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    tween.start();
    tween.pause();
    assert_eq!(tween.state(), AnimationState::Paused);
    assert!(!tween.is_running());
}

#[test]
fn test_tween_pause_not_running() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    tween.pause();
    assert_eq!(tween.state(), AnimationState::Pending);
}

#[test]
fn test_tween_resume() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    tween.start();
    tween.pause();
    tween.resume();
    assert_eq!(tween.state(), AnimationState::Running);
}

#[test]
fn test_tween_resume_not_paused() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    tween.start();
    tween.resume();
    assert_eq!(tween.state(), AnimationState::Running);
}

#[test]
fn test_tween_reset() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_millis(100));
    tween.start();
    tween.reset();
    assert_eq!(tween.state(), AnimationState::Pending);
    assert!(!tween.is_running());
    assert!(!tween.is_completed());
}

#[test]
fn test_tween_value_pending_is_from() {
    let mut tween = Tween::new(10.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.value(), 10.0);
}

#[test]
fn test_tween_progress_pending() {
    let tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.progress(), 0.0);
}

#[test]
fn test_keyframe_animation_new() {
    let anim = KeyframeAnimation::new("test");
    assert_eq!(anim.name(), "test");
    assert_eq!(anim.state(), AnimationState::Pending);
    assert_eq!(anim.duration, Duration::from_millis(300));
    assert_eq!(anim.delay, Duration::ZERO);
    assert_eq!(anim.iterations, 1);
    assert_eq!(anim.direction, AnimationDirection::Normal);
    assert_eq!(anim.fill_mode, AnimationFillMode::None);
}

#[test]
fn test_keyframe_animation_infinite_is_zero_iterations() {
    let anim = KeyframeAnimation::new("test").iterations(3).infinite();
    assert_eq!(anim.iterations, 0);
}

#[test]
fn test_keyframe_animation_before_start_shows_the_first_keyframe() {
    // Added out of order: the 0% frame is still the first
    let mut anim = KeyframeAnimation::new("test")
        .keyframe(100, |kf| kf.set("opacity", 1.0))
        .keyframe(0, |kf| kf.set("opacity", 0.2));
    assert_eq!(anim.get("opacity"), 0.2);
    // No keyframes at all: 0
    assert_eq!(KeyframeAnimation::new("empty").get("opacity"), 0.0);
}

#[test]
fn test_keyframe_animation_pause_resume() {
    let mut anim = KeyframeAnimation::new("test").duration(Duration::from_secs(1));
    anim.start();
    anim.pause();
    assert_eq!(anim.state(), AnimationState::Paused);
    anim.resume();
    assert!(anim.is_running());
}

#[test]
fn test_keyframe_animation_reset() {
    let mut anim = KeyframeAnimation::new("test");
    anim.start();
    anim.reset();
    assert_eq!(anim.state(), AnimationState::Pending);
}

#[test]
fn test_keyframe_animation_progress_pending() {
    let anim = KeyframeAnimation::new("test");
    assert_eq!(anim.progress(), 0.0);
}

#[test]
fn test_animation_direction_default() {
    let dir = AnimationDirection::default();
    assert_eq!(dir, AnimationDirection::Normal);
}

#[test]
fn test_animation_fill_mode_default() {
    let fill = AnimationFillMode::default();
    assert_eq!(fill, AnimationFillMode::None);
}

#[test]
fn test_css_keyframe_new() {
    let kf = CssKeyframe::new(50);
    assert_eq!(kf.percent, 50);
    assert!(kf.properties.is_empty());
}

#[test]
fn test_css_keyframe_new_clamped() {
    let kf = CssKeyframe::new(150);
    assert_eq!(kf.percent, 100);
}

#[test]
fn test_css_keyframe_set() {
    let kf = CssKeyframe::new(0).set("opacity", 0.5);
    assert_eq!(kf.get("opacity"), Some(0.5));
}

#[test]
fn test_css_keyframe_get_missing() {
    let kf = CssKeyframe::new(0);
    assert_eq!(kf.get("opacity"), None);
}

#[test]
fn test_css_keyframe_multiple_properties() {
    let kf = CssKeyframe::new(50)
        .set("opacity", 1.0)
        .set("scale", 1.5)
        .set("x", 100.0);
    assert_eq!(kf.get("opacity"), Some(1.0));
    assert_eq!(kf.get("scale"), Some(1.5));
    assert_eq!(kf.get("x"), Some(100.0));
}

#[test]
fn test_stagger() {
    let stagger = Stagger::new(5, Duration::from_millis(50));
    assert_eq!(stagger.delay_for(0), Duration::ZERO);
    assert_eq!(stagger.delay_for(1), Duration::from_millis(50));
    assert_eq!(stagger.delay_for(4), Duration::from_millis(200));
    // The last delay, then the item itself
    assert_eq!(
        stagger.total_duration(Duration::from_millis(100)),
        Duration::from_millis(300)
    );
}

#[test]
fn test_stagger_start_delay_comes_before_every_item() {
    let stagger =
        Stagger::new(3, Duration::from_millis(100)).start_delay(Duration::from_millis(50));
    assert_eq!(stagger.delay_for(0), Duration::from_millis(50));
    assert_eq!(stagger.delay_for(1), Duration::from_millis(150));
    assert_eq!(stagger.delay_for(2), Duration::from_millis(250));
    assert_eq!(
        stagger.total_duration(Duration::from_millis(100)),
        Duration::from_millis(350)
    );
}

#[test]
fn test_stagger_with_no_or_one_item() {
    // No items: only the start delay, and nothing to run
    let none = Stagger::new(0, Duration::from_millis(50)).start_delay(Duration::from_millis(30));
    assert_eq!(none.delay_for(0), Duration::from_millis(30));
    assert_eq!(
        none.total_duration(Duration::from_millis(100)),
        Duration::ZERO
    );
    assert!(none.apply(|_| KeyframeAnimation::new("x")).is_empty());

    // One item starts at once, with an easing too
    let one = Stagger::new(1, Duration::from_millis(50)).easing(revue::style::easing::ease_out);
    assert_eq!(one.delay_for(0), Duration::ZERO);
    assert_eq!(
        one.total_duration(Duration::from_millis(100)),
        Duration::from_millis(100)
    );
}

#[test]
fn test_stagger_apply_sets_each_delay() {
    let stagger = Stagger::new(3, Duration::from_millis(50)).start_delay(Duration::from_millis(10));
    let animations = stagger
        .apply(|i| KeyframeAnimation::new(format!("anim-{i}")).delay(Duration::from_secs(9)));
    let got: Vec<(&str, Duration)> = animations.iter().map(|a| (a.name(), a.delay)).collect();
    assert_eq!(
        got,
        [
            ("anim-0", Duration::from_millis(10)),
            ("anim-1", Duration::from_millis(60)),
            ("anim-2", Duration::from_millis(110)),
        ]
    );
}

#[test]
fn test_stagger_with_easing_spreads_the_total_delay_along_the_curve() {
    // 5 items, 100 ms apart: 400 ms in all, placed by ease_in (t * t)
    let stagger = Stagger::new(5, Duration::from_millis(100))
        .start_delay(Duration::from_millis(30))
        .easing(revue::style::easing::ease_in);
    for (index, ms) in [(0, 30.0), (1, 55.0), (2, 130.0), (3, 255.0), (4, 430.0)] {
        let got = stagger.delay_for(index).as_secs_f64() * 1000.0;
        assert!(
            (got - ms).abs() < 1e-3,
            "item {index}: {got} ms, expected {ms}"
        );
    }
}

/// An easing that dips below 0 gives no delay rather than a panic (#1971)
#[test]
fn test_stagger_with_a_negative_eased_delay_is_zero() {
    let stagger = Stagger::new(3, Duration::from_millis(100))
        .start_delay(Duration::from_millis(30))
        .easing(|t| t - 0.5);
    // t = 0 and 0.5 give -0.5 and 0: no delay past the start delay
    assert_eq!(stagger.delay_for(0), Duration::from_millis(30));
    assert_eq!(stagger.delay_for(1), Duration::from_millis(30));
    // t = 1 gives 0.5 of the 200 ms spread
    assert_eq!(stagger.delay_for(2), Duration::from_millis(130));
}

#[test]
fn test_stagger_with_a_nan_eased_delay_is_zero() {
    let stagger = Stagger::new(3, Duration::from_millis(100))
        .start_delay(Duration::from_millis(30))
        .easing(|_| f32::NAN);
    assert_eq!(stagger.delay_for(1), Duration::from_millis(30));
    let endless = Stagger::new(3, Duration::from_millis(100)).easing(|_| f32::INFINITY);
    assert_eq!(endless.delay_for(1), Duration::MAX);
    let below = Stagger::new(3, Duration::from_millis(100)).easing(|_| f32::NEG_INFINITY);
    assert_eq!(below.delay_for(1), Duration::ZERO);
}

#[test]
fn test_stagger_delay_too_large_for_a_duration_saturates() {
    let stagger = Stagger::new(3, Duration::MAX);
    assert_eq!(stagger.delay_for(0), Duration::ZERO);
    assert_eq!(stagger.delay_for(2), Duration::MAX);
    assert_eq!(
        stagger.total_duration(Duration::from_secs(1)),
        Duration::MAX
    );
    // The start delay adds to the largest delay without overflowing
    let started = Stagger::new(3, Duration::MAX).start_delay(Duration::from_secs(1));
    assert_eq!(started.delay_for(2), Duration::MAX);
    assert_eq!(started.delay_for(0), Duration::from_secs(1));
}

proptest::proptest! {
    /// Whatever the easing gives, `delay_for` and `total_duration` give a
    /// duration: at least the start delay, and never a panic
    #[test]
    fn stagger_delay_never_panics(
        eased in proptest::num::f32::ANY,
        count in 0usize..10,
        index in 0usize..12,
        delay_ms in proptest::prop_oneof![0u64..1_000, proptest::strategy::Just(u64::MAX)],
        start_ms in proptest::prop_oneof![0u64..1_000, proptest::strategy::Just(u64::MAX)],
    ) {
        // An `fn` easing cannot capture `eased`, so it goes through a thread
        // local
        thread_local!(static EASED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) });
        EASED.with(|e| e.set(eased));
        let stagger = Stagger::new(count, Duration::from_millis(delay_ms))
            .start_delay(Duration::from_millis(start_ms))
            .easing(|_| EASED.with(|e| e.get()));
        let got = stagger.delay_for(index);
        proptest::prop_assert!(got >= Duration::from_millis(start_ms));
        let item = Duration::from_millis(delay_ms);
        let total = stagger.total_duration(item);
        if count > 0 {
            proptest::prop_assert!(total >= item);
        } else {
            proptest::prop_assert_eq!(total, Duration::ZERO);
        }
    }
}

#[test]
fn test_group_total_duration_counts_delays_and_iterations() {
    // a: 20 ms delay, then 3 runs of 100 ms; b: 2 runs of 150 ms
    let a = || {
        KeyframeAnimation::new("a")
            .duration(Duration::from_millis(100))
            .delay(Duration::from_millis(20))
            .iterations(3)
    };
    let b = || {
        KeyframeAnimation::new("b")
            .duration(Duration::from_millis(150))
            .iterations(2)
    };
    let parallel = AnimationGroup::parallel()
        .with_animation(a())
        .with_animation(b());
    assert_eq!(parallel.total_duration(), Duration::from_millis(320));
    let sequential = AnimationGroup::sequential()
        .with_animation(a())
        .with_animation(b());
    assert_eq!(sequential.total_duration(), Duration::from_millis(620));

    assert_eq!(AnimationGroup::parallel().total_duration(), Duration::ZERO);
    assert_eq!(
        AnimationGroup::sequential().total_duration(),
        Duration::ZERO
    );
}

#[test]
fn test_group_total_duration_with_an_endless_animation_is_max() {
    let endless = || {
        KeyframeAnimation::new("spin")
            .duration(Duration::from_millis(100))
            .iterations(0)
    };
    let short = || KeyframeAnimation::new("a").duration(Duration::from_millis(100));
    for group in [
        AnimationGroup::parallel()
            .with_animation(short())
            .with_animation(endless()),
        AnimationGroup::sequential()
            .with_animation(endless())
            .with_animation(short()),
    ] {
        assert_eq!(group.total_duration(), Duration::MAX);
    }

    // A total too long for a Duration saturates instead of panicking
    let huge = || {
        KeyframeAnimation::new("huge")
            .duration(Duration::MAX / 2)
            .iterations(1)
    };
    let group = AnimationGroup::sequential()
        .with_animation(huge())
        .with_animation(huge())
        .with_animation(huge());
    assert_eq!(group.total_duration(), Duration::MAX);
}

#[test]
fn test_group_mode_default_is_parallel() {
    assert_eq!(GroupMode::default(), GroupMode::Parallel);
}

#[test]
fn test_animation_drives_every_tween() {
    use AnimationState::{Paused, Pending, Running};
    let tween = || Tween::new(0.0, 1.0, Duration::from_secs(1));
    let mut anim = Animation::new("pair").tween(tween()).tween(tween());
    assert_eq!(anim.name, "pair");
    let states = |a: &Animation| a.tweens.iter().map(Tween::state).collect::<Vec<_>>();

    anim.start();
    assert_eq!(states(&anim), [Running, Running]);
    anim.pause();
    assert_eq!(states(&anim), [Paused, Paused]);
    anim.resume();
    assert_eq!(states(&anim), [Running, Running]);
    anim.reset();
    assert_eq!(states(&anim), [Pending, Pending]);
    assert!(!anim.is_completed());
}

#[test]
fn test_animation_without_tweens_is_completed() {
    assert!(Animation::new("empty").is_completed());
}
