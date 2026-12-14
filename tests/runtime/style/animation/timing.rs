//! Keyframe animations, tweens, groups and staggered sets over mock time
//!
//! The start time stays fixed: the delay is waited once, and the time past an
//! iteration's end carries on into the next (#1890).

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
fn test_choreographer_runs_a_named_group_to_its_end() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut c = Choreographer::new();
    c.add_group(
        "g",
        AnimationGroup::sequential()
            .with_animation(x_anim())
            .with_animation(x_anim()),
    );
    assert!(!c.is_completed("g"));
    c.start("g");
    time.advance_ms(150);
    c.update();
    assert!(!c.is_completed("g"));
    time.advance_ms(50);
    c.update();
    assert!(c.is_completed("g"));
}

#[test]
fn test_choreographer_staggered_set_shows_its_first_frame_before_start() {
    let mut c = Choreographer::new();
    c.add_staggered("rows", 2, ms(50), |_| {
        KeyframeAnimation::new("x")
            .keyframe(0, |k| k.set("x", 10.0))
            .keyframe(100, |k| k.set("x", 100.0))
    });
    assert_eq!(c.get_staggered("rows", 0, "x"), 10.0);
    assert_eq!(c.get_staggered("rows", 1, "x"), 10.0);
    assert!(!c.is_completed("rows"));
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

// =============================================================================
// Timing from a fixed start (#1889, #1890, #1891, #1894)
// =============================================================================

#[test]
fn test_keyframe_waits_its_delay_once() {
    let time = MockTime::new();
    let _clock = time.install();
    // 100 ms delay, then 2 iterations of 100 ms: over at 300 ms
    let mut a = x_anim().delay(ms(100)).iterations(2);
    a.start();
    time.advance_ms(200);
    assert_eq!(a.get("x"), 0.0);
    time.advance_ms(50);
    assert_eq!(a.get("x"), 50.0);
    time.advance_ms(50);
    a.get("x");
    assert_eq!(a.state(), AnimationState::Completed);
}

#[test]
fn test_keyframe_carries_the_time_past_an_iteration_end() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().iterations(2);
    a.start();
    time.advance_ms(150);
    assert_eq!(a.get("x"), 50.0);
    assert_eq!(a.progress(), 0.5);
}

#[test]
fn test_keyframe_counts_every_iteration_that_passed() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().iterations(3);
    a.start();
    time.advance_ms(250);
    assert_eq!(a.get("x"), 50.0);
    assert!(a.is_running());
    time.advance_ms(100);
    a.get("x");
    assert_eq!(a.state(), AnimationState::Completed);

    // Alternate: the third of four iterations runs forward again
    let mut a = x_anim()
        .iterations(4)
        .direction(AnimationDirection::Alternate);
    a.start();
    time.advance_ms(225);
    assert_eq!(a.get("x"), 25.0);
    time.advance_ms(100);
    assert_eq!(a.get("x"), 75.0);
}

#[test]
fn test_keyframe_pause_holds_across_an_iteration_end() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().iterations(2);
    a.start();
    time.advance_ms(90);
    a.pause();
    time.advance_ms(500);
    assert_near(a.get("x"), 90.0);
    a.resume();
    time.advance_ms(20);
    assert_near(a.get("x"), 10.0);
    assert!(a.is_running());
}

#[test]
fn test_zero_duration_is_over_at_once() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().duration(Duration::ZERO);
    a.start();
    assert!(a.is_completed());
    assert_eq!(a.get("x"), 100.0);
    assert_eq!(a.progress(), 1.0);

    // After a delay, it is over once the delay is
    let mut a = x_anim().duration(Duration::ZERO).delay(ms(50));
    a.start();
    assert_eq!(a.get("x"), 0.0);
    assert!(a.is_running());
    time.advance_ms(50);
    assert_eq!(a.get("x"), 100.0);
    assert!(a.is_completed());

    let mut t = Tween::new(0.0, 10.0, Duration::ZERO);
    t.start();
    assert_eq!(t.value(), 10.0);
    assert!(t.is_completed());
    assert_eq!(t.progress(), 1.0);
    let mut t = Tween::new(0.0, 10.0, Duration::ZERO)
        .reverse(true)
        .repeat(1);
    t.start();
    assert_eq!(t.value(), 0.0);
    assert!(t.is_completed());
}

/// x goes 10 → 90 over 100 ms, in `direction` with `fill`
fn fill_anim(direction: AnimationDirection, fill: AnimationFillMode) -> KeyframeAnimation {
    KeyframeAnimation::new("x")
        .duration(ms(100))
        .direction(direction)
        .keyframe(0, |k| k.set("x", 10.0))
        .keyframe(100, |k| k.set("x", 90.0))
        .fill_mode(fill)
}

#[test]
fn test_fills_take_the_frame_of_the_first_and_last_iteration() {
    use AnimationDirection::{Alternate, AlternateReverse, Normal, Reverse};
    // direction, iterations, backwards fill, forwards fill
    let cases = [
        (Normal, 1, 10.0, 90.0),
        (Normal, 2, 10.0, 90.0),
        (Reverse, 1, 90.0, 10.0),
        (Reverse, 2, 90.0, 10.0),
        (Alternate, 1, 10.0, 90.0),
        (Alternate, 2, 10.0, 10.0),
        (Alternate, 3, 10.0, 90.0),
        (AlternateReverse, 1, 90.0, 10.0),
        (AlternateReverse, 2, 90.0, 90.0),
    ];
    let time = MockTime::new();
    let _clock = time.install();
    for (direction, iterations, backwards, forwards) in cases {
        let case = format!("{direction:?} x{iterations}");
        let mut a = fill_anim(direction, AnimationFillMode::Both).iterations(iterations);
        assert_eq!(a.get("x"), backwards, "{case} before the start");
        a.start();
        time.advance_ms(100 * u64::from(iterations));
        assert_eq!(a.get("x"), forwards, "{case} after the end");
        assert!(a.is_completed(), "{case}");
        // Read long after the end, in one go
        let mut a = fill_anim(direction, AnimationFillMode::Forwards).iterations(iterations);
        a.start();
        time.advance_ms(1000);
        assert_eq!(a.get("x"), forwards, "{case} read late");
    }
}

#[test]
fn test_tween_waits_its_delay_once_and_carries_over() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut t = Tween::new(0.0, 10.0, ms(100)).delay(ms(100)).repeat(1);
    t.start();
    // During the delay it holds its start value
    time.advance_ms(60);
    assert_eq!(t.value(), 0.0);
    assert_eq!(t.progress(), 0.0);
    assert!(t.is_running());
    time.advance_ms(190);
    assert_eq!(t.value(), 5.0);
    time.advance_ms(50);
    assert_eq!(t.value(), 10.0);
    assert!(t.is_completed());

    let mut t = Tween::new(0.0, 10.0, ms(100)).repeat(1);
    t.start();
    time.advance_ms(150);
    assert_eq!(t.value(), 5.0);
    assert_eq!(t.progress(), 0.5);

    // Every repeat that passed counts: two repeats are over at 300 ms
    let mut t = Tween::new(0.0, 10.0, ms(100)).reverse(true).repeat(2);
    t.start();
    time.advance_ms(250);
    assert_eq!(t.value(), 5.0);
    time.advance_ms(50);
    assert_eq!(t.value(), 10.0);
    assert!(t.is_completed());
}

#[test]
fn test_tween_paused_past_its_end_finishes_nothing() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut t = Tween::new(0.0, 10.0, ms(100));
    t.start();
    time.advance_ms(120);
    t.pause();
    assert_eq!(t.value(), 10.0);
    assert_eq!(t.state(), AnimationState::Paused);
    assert_eq!(t.progress(), 1.0);
    t.resume();
    assert_eq!(t.value(), 10.0);
    assert!(t.is_completed());
}

#[test]
fn test_parallel_group_completes_without_reading_its_animations() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut g = AnimationGroup::parallel()
        .with_animation(x_anim())
        .with_animation(x_anim().duration(ms(200)));
    g.start();
    time.advance_ms(150);
    g.update();
    assert!(!g.is_completed());
    time.advance_ms(350);
    g.update();
    assert!(g.is_completed());
}

#[test]
fn test_sequential_group_chains_from_each_end_not_from_the_update() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut g = AnimationGroup::sequential()
        .with_animation(x_anim())
        .with_animation(x_anim());
    g.start();
    // Noticed 50 ms late: the second one still started at 100 ms
    time.advance_ms(150);
    g.update();
    time.advance_ms(25);
    assert_eq!(g.animations_mut()[1].get("x"), 75.0);

    // One late update runs through every animation that is already over
    let mut g = AnimationGroup::sequential()
        .with_animation(x_anim())
        .with_animation(x_anim())
        .with_animation(x_anim());
    g.start();
    time.advance_ms(250);
    g.update();
    let states: Vec<_> = g.animations_mut().iter().map(|a| a.state()).collect();
    use AnimationState::{Completed, Running};
    assert_eq!(states, [Completed, Completed, Running]);
    assert_eq!(g.animations_mut()[2].get("x"), 50.0);
    time.advance_ms(50);
    g.update();
    assert!(g.is_completed());
}

#[test]
fn test_choreographer_update_advances_staggered_sets() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut c = Choreographer::new();
    c.add_staggered("list", 3, ms(10), |_| x_anim());
    c.start("list");
    time.advance_ms(200);
    assert!(!c.is_completed("list"));
    c.update();
    assert!(c.is_completed("list"));
}

#[test]
fn test_keyframe_interpolates_inside_each_segment() {
    // Three frames, none at zero, so each segment's start and width count
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = KeyframeAnimation::new("x")
        .duration(ms(100))
        .keyframe(0, |k| k.set("x", 10.0))
        .keyframe(50, |k| k.set("x", 30.0))
        .keyframe(100, |k| k.set("x", 90.0));
    a.start();
    time.advance_ms(25);
    assert_near(a.get("x"), 20.0);
    time.advance_ms(50);
    assert_near(a.get("x"), 60.0);
}

#[test]
fn test_sequential_group_leaves_a_paused_animation_paused() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut group = AnimationGroup::sequential()
        .with_animation(x_anim())
        .with_animation(x_anim());
    group.start();
    time.advance_ms(150);
    group.update();
    assert!(group.animations_mut()[1].is_running());

    group.animations_mut()[1].pause();
    time.advance_ms(10);
    group.update();
    assert_eq!(group.animations_mut()[1].state(), AnimationState::Paused);
    assert_near(group.animations_mut()[1].get("x"), 50.0);
}

// =============================================================================
// get_if_in_effect: the fill modes, as in CSS (#1910)
// =============================================================================

/// `x_anim` with a 100 ms delay and the given fill, started
fn delayed(fill: AnimationFillMode) -> KeyframeAnimation {
    let mut a = x_anim().delay(ms(100)).fill_mode(fill);
    a.start();
    a
}

#[test]
fn test_in_effect_during_the_delay_only_with_a_backwards_fill() {
    let time = MockTime::new();
    let _clock = time.install();
    for (fill, during_delay) in [
        (AnimationFillMode::None, None),
        (AnimationFillMode::Forwards, None),
        (AnimationFillMode::Backwards, Some(0.0)),
        (AnimationFillMode::Both, Some(0.0)),
    ] {
        let mut a = delayed(fill);
        time.advance_ms(50);
        assert_eq!(a.get_if_in_effect("x"), during_delay, "{fill:?}");
        // get holds the first frame either way
        assert_eq!(a.get("x"), 0.0, "{fill:?}");
        time.advance_ms(100);
        assert_eq!(a.get_if_in_effect("x"), Some(50.0), "{fill:?} running");
        time.advance_ms(1000);
    }
}

#[test]
fn test_in_effect_after_the_end_only_with_a_forwards_fill() {
    let time = MockTime::new();
    let _clock = time.install();
    for (fill, after_end) in [
        (AnimationFillMode::None, None),
        (AnimationFillMode::Forwards, Some(100.0)),
        (AnimationFillMode::Backwards, None),
        (AnimationFillMode::Both, Some(100.0)),
    ] {
        let mut a = delayed(fill);
        time.advance_ms(250);
        assert_eq!(a.get_if_in_effect("x"), after_end, "{fill:?}");
        assert_eq!(a.state(), AnimationState::Completed);
        // get holds the last frame either way
        assert_eq!(a.get("x"), 100.0, "{fill:?}");
    }
}

#[test]
fn test_in_effect_before_start_and_for_an_unset_property_is_none() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim().fill_mode(AnimationFillMode::Both);
    assert_eq!(a.get_if_in_effect("x"), None);
    a.start();
    time.advance_ms(50);
    assert_eq!(a.get_if_in_effect("x"), Some(50.0));
    assert_eq!(a.get_if_in_effect("y"), None);
    assert_eq!(a.get("y"), 0.0);

    // Paused, it applies at the paused frame
    a.pause();
    time.advance_ms(30);
    assert_eq!(a.get_if_in_effect("x"), Some(50.0));
}

#[test]
fn test_in_effect_fill_frames_follow_the_direction() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = x_anim()
        .delay(ms(100))
        .direction(AnimationDirection::Alternate)
        .iterations(2)
        .fill_mode(AnimationFillMode::Both);
    a.start();
    time.advance_ms(50);
    assert_eq!(a.get_if_in_effect("x"), Some(0.0));
    // The second iteration runs back, so it ends on 0%
    time.advance_ms(300);
    assert_eq!(a.get_if_in_effect("x"), Some(0.0));

    let mut a = x_anim()
        .direction(AnimationDirection::Reverse)
        .fill_mode(AnimationFillMode::Both)
        .delay(ms(100));
    a.start();
    time.advance_ms(50);
    assert_eq!(a.get_if_in_effect("x"), Some(100.0));
}

#[test]
fn test_in_effect_with_zero_duration_applies_only_with_a_forwards_fill() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut none = x_anim().duration(Duration::ZERO);
    none.start();
    assert_eq!(none.get_if_in_effect("x"), None);
    let mut forwards = x_anim()
        .duration(Duration::ZERO)
        .fill_mode(AnimationFillMode::Forwards);
    forwards.start();
    assert_eq!(forwards.get_if_in_effect("x"), Some(100.0));
}

#[test]
fn test_tween_runs_back_from_a_nonzero_end() {
    let time = MockTime::new();
    let _clock = time.install();
    // The second run goes back from 30 to 10
    let mut t = Tween::new(10.0, 30.0, ms(100)).reverse(true).repeat(1);
    t.start();
    time.advance_ms(25);
    assert_near(t.value(), 15.0);
    time.advance_ms(100);
    assert_near(t.value(), 25.0);
}

#[test]
fn test_tween_presets_use_their_own_curve_and_duration() {
    use revue::style::{easing, Animations};
    let time = MockTime::new();
    let _clock = time.install();
    for (name, mut tween, curve) in [
        (
            "fade_in",
            Animations::fade_in(ms(100)),
            easing::ease_out as fn(f32) -> f32,
        ),
        ("scale_up", Animations::scale_up(ms(100)), easing::back_out),
        ("bounce", Animations::bounce(ms(100)), easing::bounce_out),
    ] {
        tween.start();
        time.advance_ms(40);
        let got = tween.value();
        assert!((got - curve(0.4)).abs() < 1e-4, "{name}: {got}");
        time.advance_ms(60);
        assert_eq!(tween.value(), 1.0, "{name}");
        assert!(tween.is_completed(), "{name}");
    }
}

#[test]
fn test_tween_presets_run_between_their_own_ends() {
    use revue::style::{easing, Animations};
    let time = MockTime::new();
    let _clock = time.install();
    for (name, mut tween, from, to, curve) in [
        (
            "fade_out",
            Animations::fade_out(ms(100)),
            1.0,
            0.0,
            easing::ease_in as fn(f32) -> f32,
        ),
        (
            "slide_in_left",
            Animations::slide_in_left(30.0, ms(100)),
            -30.0,
            0.0,
            easing::ease_out_cubic,
        ),
        (
            "slide_in_right",
            Animations::slide_in_right(30.0, ms(100)),
            30.0,
            0.0,
            easing::ease_out_cubic,
        ),
    ] {
        assert_eq!(tween.value(), from, "{name} before start");
        tween.start();
        time.advance_ms(40);
        let want = from + (to - from) * curve(0.4);
        assert_near(tween.value(), want);
        time.advance_ms(60);
        assert_eq!(tween.value(), to, "{name}");
        assert!(tween.is_completed(), "{name}");
    }
}

#[test]
fn test_pulse_goes_up_and_back_without_end() {
    use revue::style::{easing, Animations};
    let time = MockTime::new();
    let _clock = time.install();
    let mut pulse = Animations::pulse(ms(100));
    pulse.start();
    time.advance_ms(40);
    assert_near(pulse.value(), 1.0 + 0.2 * easing::ease_in_out(0.4));
    // The second run comes back from 1.2
    time.advance_ms(100);
    assert_near(pulse.value(), 1.2 - 0.2 * easing::ease_in_out(0.4));
    // Still going a long time later
    time.advance_ms(1_000_000);
    pulse.value();
    assert!(pulse.is_running());
}

#[test]
fn test_tween_easing_shapes_the_value() {
    use revue::style::easing;
    let time = MockTime::new();
    let _clock = time.install();
    let mut linear = Tween::new(0.0, 100.0, ms(100));
    let mut eased = Tween::new(0.0, 100.0, ms(100)).easing(easing::ease_in);
    linear.start();
    eased.start();
    time.advance_ms(50);
    assert_near(linear.value(), 50.0);
    assert_near(eased.value(), 25.0);
}

#[test]
fn test_keyframe_easing_and_cubic_bezier_shape_the_value() {
    use revue::style::easing;
    let time = MockTime::new();
    let _clock = time.install();
    let mut eased = x_anim().easing(easing::ease_in);
    // CSS ease-in: 0.3154 of the way at half the time
    let mut bezier = x_anim().cubic_bezier(0.42, 0.0, 1.0, 1.0);
    eased.start();
    bezier.start();
    time.advance_ms(50);
    assert_near(eased.get("x"), 25.0);
    let got = bezier.get("x");
    assert!((got - 31.5357).abs() < 1e-2, "{got}");
}

#[test]
fn test_animation_completes_when_every_tween_has() {
    use revue::style::Animation;
    let time = MockTime::new();
    let _clock = time.install();
    let mut anim = Animation::new("pair")
        .tween(Tween::new(0.0, 1.0, ms(100)))
        .tween(Tween::new(0.0, 1.0, ms(200)));
    anim.start();
    assert!(!anim.is_completed());
    time.advance_ms(150);
    for t in &mut anim.tweens {
        t.value();
    }
    assert!(!anim.is_completed());
    time.advance_ms(100);
    for t in &mut anim.tweens {
        t.value();
    }
    assert!(anim.is_completed());
}

// =============================================================================
// Keyframes that set only some properties (#1969)
// =============================================================================

#[test]
fn test_keyframe_interpolates_a_property_only_between_frames_that_set_it() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = KeyframeAnimation::new("partial")
        .duration(ms(100))
        .keyframe(0, |k| k.set("opacity", 0.0).set("x", 0.0))
        .keyframe(50, |k| k.set("opacity", 1.0))
        .keyframe(100, |k| k.set("x", 100.0));
    a.start();
    time.advance_ms(25);
    assert_near(a.get("x"), 25.0);
    assert_near(a.get("opacity"), 0.5);
    time.advance_ms(25);
    assert_near(a.get("x"), 50.0);
    assert_near(a.get("opacity"), 1.0);
    time.advance_ms(25);
    assert_near(a.get("x"), 75.0);
    // Past the last frame that sets it, a property holds that frame's value
    assert_near(a.get("opacity"), 1.0);
}

#[test]
fn test_keyframe_holds_a_property_before_the_first_frame_that_sets_it() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = KeyframeAnimation::new("late")
        .duration(ms(100))
        .keyframe(0, |k| k.set("x", 0.0))
        .keyframe(40, |k| k.set("y", 7.0))
        .keyframe(100, |k| k.set("x", 100.0).set("y", 9.0));
    a.start();
    time.advance_ms(20);
    assert_near(a.get("y"), 7.0);
    time.advance_ms(50);
    assert_near(a.get("y"), 8.0);
    // A property no keyframe sets still gives 0
    assert_eq!(a.get("z"), 0.0);
}

#[test]
fn test_keyframes_at_the_same_percent_merge_with_the_later_winning() {
    let time = MockTime::new();
    let _clock = time.install();
    let mut a = KeyframeAnimation::new("dup")
        .duration(ms(100))
        .keyframe(0, |k| k.set("x", 0.0).set("y", 0.0))
        .keyframe(50, |k| k.set("x", 10.0).set("y", 1.0))
        .keyframe(50, |k| k.set("y", 5.0))
        .keyframe(100, |k| k.set("x", 20.0).set("y", 15.0));
    a.start();
    time.advance_ms(25);
    assert_near(a.get("x"), 5.0);
    assert_near(a.get("y"), 2.5);
    time.advance_ms(25);
    assert_near(a.get("x"), 10.0);
    assert_near(a.get("y"), 5.0);
    time.advance_ms(25);
    assert_near(a.get("x"), 15.0);
    assert_near(a.get("y"), 10.0);
}

proptest::proptest! {
    /// Under a linear easing, each property stays between the smallest and
    /// largest value a keyframe sets for it, whatever the percents
    /// (duplicates included) and whichever properties each frame sets.
    #[test]
    fn keyframe_values_stay_within_the_values_set(
        frames in proptest::collection::vec(
            (0u8..=100, proptest::option::of(-100.0f32..100.0), proptest::option::of(-100.0f32..100.0)),
            1..6,
        ),
        at in 0u64..=100,
    ) {
        let time = MockTime::new();
        let _clock = time.install();
        let mut a = KeyframeAnimation::new("random").duration(ms(100));
        for &(percent, x, y) in &frames {
            a = a.keyframe(percent, |mut k| {
                if let Some(x) = x {
                    k = k.set("x", x);
                }
                if let Some(y) = y {
                    k = k.set("y", y);
                }
                k
            });
        }
        a.start();
        time.advance_ms(at);
        for (name, pick) in [("x", 1usize), ("y", 2)] {
            let set: Vec<f32> = frames
                .iter()
                .filter_map(|f| if pick == 1 { f.1 } else { f.2 })
                .collect();
            let got = a.get(name);
            if set.is_empty() {
                proptest::prop_assert_eq!(got, 0.0);
            } else {
                let lo = set.iter().copied().fold(f32::INFINITY, f32::min);
                let hi = set.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                proptest::prop_assert!(
                    got >= lo - 1e-3 && got <= hi + 1e-3,
                    "{} = {} at {}% is outside {}..={}", name, got, at, lo, hi
                );
            }
        }
    }
}

#[test]
fn test_sequential_group_started_again_runs_every_animation_again() {
    // #1970: the later animations were still completed from the first run,
    // so a restart played only the first one
    let time = MockTime::new();
    let _clock = time.install();
    let mut g = AnimationGroup::sequential()
        .with_animation(x_anim())
        .with_animation(x_anim().delay(ms(20)))
        .with_animation(x_anim());
    assert_eq!(g.total_duration(), ms(320));
    g.start();
    time.advance_ms(320);
    g.update();
    assert!(g.is_completed());

    g.start();
    let states = |g: &mut AnimationGroup| -> Vec<AnimationState> {
        g.animations_mut().iter().map(|a| a.state()).collect()
    };
    use AnimationState::{Completed, Pending, Running};
    assert_eq!(states(&mut g), [Running, Pending, Pending]);
    assert!(!g.is_completed());

    time.advance_ms(150);
    g.update();
    assert_eq!(states(&mut g), [Completed, Running, Pending]);
    // 50 ms after the first ended: the delay of 20 and 30 ms into the run
    assert_near(g.animations_mut()[1].get("x"), 30.0);

    time.advance_ms(169);
    g.update();
    assert_eq!(states(&mut g), [Completed, Completed, Running]);
    assert!(!g.is_completed());

    time.advance_ms(1);
    g.update();
    assert_eq!(states(&mut g), [Completed, Completed, Completed]);
    assert!(g.is_completed());
}
