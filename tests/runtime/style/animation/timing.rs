//! Keyframe animations, tweens, groups and staggered sets over mock time
//!
//! Reads land exactly on iteration ends, so the expected values hold whether
//! or not the time past an iteration end carries over (#1890).

use revue::style::{
    AnimationDirection, AnimationFillMode, AnimationGroup, AnimationState, Choreographer,
    KeyframeAnimation, Tween,
};
use revue::testing::MockTime;
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Equal up to f32 rounding of a time ratio
fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "{actual} is not {expected}"
    );
}

/// x goes 0 → 100 over 100 ms
fn x_anim() -> KeyframeAnimation {
    KeyframeAnimation::new("x")
        .duration(ms(100))
        .keyframe(0, |k| k.set("x", 0.0))
        .keyframe(100, |k| k.set("x", 100.0))
}

// =============================================================================
// KeyframeAnimation
// =============================================================================

#[test]
fn test_keyframe_holds_at_zero_during_its_delay() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().delay(ms(100));
    a.start();
    time.advance_ms(50);
    assert_eq!(a.progress(), 0.0);
    assert_eq!(a.get("x"), 0.0);
    assert!(a.is_running());

    time.advance_ms(100);
    assert_eq!(a.progress(), 0.5);
    assert_eq!(a.get("x"), 50.0);
}

#[test]
fn test_keyframe_runs_each_iteration_then_completes() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().iterations(2);
    a.start();
    time.advance_ms(100);
    a.get("x");
    assert_eq!(a.state(), AnimationState::Running);
    time.advance_ms(50);
    assert_eq!(a.get("x"), 50.0);
    time.advance_ms(50);
    a.get("x");
    assert_eq!(a.state(), AnimationState::Completed);
    assert_eq!(a.progress(), 1.0);
}

#[test]
fn test_keyframe_infinite_never_completes() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().infinite();
    a.start();
    for _ in 0..5 {
        time.advance_ms(100);
        a.get("x");
        assert!(a.is_running());
    }
    time.advance_ms(25);
    assert_eq!(a.get("x"), 25.0);
}

#[test]
fn test_keyframe_directions() {
    let time = MockTime::new();
    let _clock = time.install();

    let mut a = x_anim().direction(AnimationDirection::Reverse);
    a.start();
    time.advance_ms(25);
    assert_eq!(a.get("x"), 75.0);

    // Alternate: forward first, backward on the second iteration
    let mut a = x_anim()
        .iterations(2)
        .direction(AnimationDirection::Alternate);
    a.start();
    time.advance_ms(25);
    assert_eq!(a.get("x"), 25.0);
    time.advance_ms(75);
    a.get("x");
    time.advance_ms(25);
    assert_eq!(a.get("x"), 75.0);

    // AlternateReverse: backward first, forward on the second iteration
    let mut a = x_anim()
        .iterations(2)
        .direction(AnimationDirection::AlternateReverse);
    a.start();
    time.advance_ms(25);
    assert_eq!(a.get("x"), 75.0);
    time.advance_ms(75);
    a.get("x");
    time.advance_ms(25);
    assert_eq!(a.get("x"), 25.0);
}

#[test]
fn test_keyframe_fill_backwards_shows_the_first_keyframe_before_start() {
    for fill in [AnimationFillMode::Backwards, AnimationFillMode::Both] {
        let mut a = KeyframeAnimation::new("x")
            .duration(ms(100))
            .keyframe(0, |k| k.set("x", 10.0))
            .keyframe(100, |k| k.set("x", 90.0))
            .fill_mode(fill);
        assert_eq!(a.get("x"), 10.0, "{fill:?}");
    }
}

#[test]
fn test_keyframe_fill_forwards_holds_the_last_keyframe_after_the_end() {
    let time = MockTime::new();
    let _clock = time.install();
    for fill in [AnimationFillMode::Forwards, AnimationFillMode::Both] {
        let mut a = KeyframeAnimation::new("x")
            .duration(ms(100))
            .keyframe(0, |k| k.set("x", 10.0))
            .keyframe(100, |k| k.set("x", 90.0))
            .fill_mode(fill);
        a.start();
        time.advance_ms(100);
        assert_eq!(a.get("x"), 90.0, "{fill:?}");
        assert!(a.is_completed());
    }
}

#[test]
fn test_keyframe_pause_and_resume_only_from_the_right_state() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim();
    a.pause();
    assert_eq!(a.state(), AnimationState::Pending);
    a.start();
    a.resume();
    assert_eq!(a.state(), AnimationState::Running);

    time.advance_ms(30);
    a.pause();
    a.pause();
    time.advance_ms(500);
    assert_eq!(a.state(), AnimationState::Paused);
    assert_near(a.progress(), 0.3);
    assert_near(a.get("x"), 30.0);

    a.resume();
    time.advance_ms(20);
    assert_near(a.progress(), 0.5);
    assert_near(a.get("x"), 50.0);
}

// =============================================================================
// Tween
// =============================================================================

#[test]
fn test_tween_repeat_runs_the_same_way_again() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut t = Tween::new(0.0, 10.0, ms(100)).repeat(1);
    t.start();
    time.advance_ms(100);
    assert_eq!(t.value(), 0.0);
    assert!(t.is_running());
    time.advance_ms(50);
    assert_eq!(t.value(), 5.0);
    time.advance_ms(50);
    assert_eq!(t.value(), 10.0);
    assert!(t.is_completed());
    assert_eq!(t.value(), 10.0);
}

#[test]
fn test_tween_reverse_repeat_comes_back() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut t = Tween::new(0.0, 10.0, ms(100)).reverse(true).repeat(1);
    t.start();
    time.advance_ms(25);
    assert_eq!(t.value(), 2.5);
    time.advance_ms(75);
    assert_eq!(t.value(), 10.0);
    time.advance_ms(25);
    assert_eq!(t.value(), 7.5);
    time.advance_ms(75);
    assert_eq!(t.value(), 0.0);
    assert!(t.is_completed());
    // Completed on the way back: it stays at the start
    assert_eq!(t.value(), 0.0);
}

#[test]
fn test_tween_pause_holds_and_resume_goes_on() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut t = Tween::new(0.0, 10.0, ms(100));
    t.start();
    time.advance_ms(30);
    t.pause();
    time.advance_ms(500);
    assert_near(t.value(), 3.0);
    assert_eq!(t.state(), AnimationState::Paused);
    t.resume();
    time.advance_ms(20);
    assert_near(t.value(), 5.0);
}

// =============================================================================
// AnimationGroup and Choreographer
// =============================================================================

#[test]
fn test_group_update_before_start_does_nothing() {
    let mut g = AnimationGroup::parallel();
    g.update();
    assert!(!g.is_completed());
}

#[test]
fn test_empty_groups_complete_on_the_first_update() {
    for mut g in [AnimationGroup::parallel(), AnimationGroup::sequential()] {
        g.start();
        g.update();
        assert!(g.is_completed());
    }
}

#[test]
fn test_parallel_group_completes_when_all_animations_have() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut g = AnimationGroup::parallel()
        .with_animation(x_anim())
        .with_animation(x_anim().duration(ms(200)));
    g.start();
    assert!(g.animations_mut().iter().all(|a| a.is_running()));

    time.advance_ms(100);
    for a in g.animations_mut() {
        a.get("x");
    }
    g.update();
    assert!(!g.is_completed());

    time.advance_ms(100);
    for a in g.animations_mut() {
        a.get("x");
    }
    g.update();
    assert!(g.is_completed());
}

#[test]
fn test_sequential_group_starts_each_animation_after_the_last() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut g = AnimationGroup::sequential()
        .with_animation(x_anim())
        .with_animation(x_anim())
        .with_animation(x_anim());
    g.start();
    let states = |g: &mut AnimationGroup| -> Vec<AnimationState> {
        g.animations_mut().iter().map(|a| a.state()).collect()
    };
    use AnimationState::{Completed, Pending, Running};
    assert_eq!(states(&mut g), [Running, Pending, Pending]);

    // While the first runs, nothing else starts
    time.advance_ms(50);
    g.animations_mut()[0].get("x");
    g.update();
    assert_eq!(states(&mut g), [Running, Pending, Pending]);

    time.advance_ms(50);
    g.animations_mut()[0].get("x");
    g.update();
    assert_eq!(states(&mut g), [Completed, Running, Pending]);

    time.advance_ms(100);
    g.animations_mut()[1].get("x");
    g.update();
    assert_eq!(states(&mut g), [Completed, Completed, Running]);
    assert!(!g.is_completed());

    time.advance_ms(100);
    g.animations_mut()[2].get("x");
    g.update();
    assert_eq!(states(&mut g), [Completed, Completed, Completed]);
    assert!(g.is_completed());
}

#[test]
fn test_choreographer_staggered_set_starts_and_completes() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut c = Choreographer::new();
    c.add_staggered("rows", 2, ms(50), |_| x_anim());
    assert!(!c.is_completed("rows"));
    c.start("rows");

    time.advance_ms(100);
    assert_eq!(c.get_staggered("rows", 0, "x"), 100.0);
    assert_eq!(c.get_staggered("rows", 1, "x"), 50.0);
    assert!(!c.is_completed("rows"));

    time.advance_ms(50);
    assert_eq!(c.get_staggered("rows", 1, "x"), 100.0);
    assert!(c.is_completed("rows"));
    // Unknown names and indexes
    assert_eq!(c.get_staggered("rows", 2, "x"), 0.0);
    assert_eq!(c.get_staggered("cols", 0, "x"), 0.0);
    assert!(c.is_completed("cols"));
}

#[test]
fn test_choreographer_starts_and_updates_a_named_group() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut c = Choreographer::new();
    c.add_group("g", AnimationGroup::parallel());
    c.start("missing");
    c.update();
    assert!(!c.is_completed("g"));
    c.start("g");
    c.update();
    assert!(c.is_completed("g"));
}
