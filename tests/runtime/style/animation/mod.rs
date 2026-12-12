//! Animation tests

mod easing;
mod presets;
mod timing;

use revue::style::{
    AnimationDirection, AnimationFillMode, AnimationGroup, AnimationState, CssKeyframe,
    KeyframeAnimation, Stagger, Tween,
};
use std::time::Duration;

#[test]
fn test_animation_state_eq() {
    assert_eq!(AnimationState::Pending, AnimationState::Pending);
    assert_eq!(AnimationState::Running, AnimationState::Running);
    assert_eq!(AnimationState::Paused, AnimationState::Paused);
    assert_eq!(AnimationState::Completed, AnimationState::Completed);
}

#[test]
fn test_animation_state_clone() {
    let state = AnimationState::Running;
    let copied = state;
    assert_eq!(state, copied);
}

#[test]
fn test_tween_new() {
    let tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.state(), AnimationState::Pending);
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
fn test_tween_value_pending() {
    let mut tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.value(), 0.0);
}

#[test]
fn test_tween_progress_pending() {
    let tween = Tween::new(0.0, 100.0, Duration::from_secs(1));
    assert_eq!(tween.progress(), 0.0);
}

#[test]
fn test_tween_is_completed() {
    let tween = Tween::new(0.0, 100.0, Duration::from_millis(1));
    assert!(!tween.is_completed());
}

#[test]
fn test_keyframe_animation_new() {
    let anim = KeyframeAnimation::new("test");
    assert_eq!(anim.name(), "test");
    assert_eq!(anim.state(), AnimationState::Pending);
}

#[test]
fn test_keyframe_animation_keyframe() {
    let anim = KeyframeAnimation::new("test")
        .keyframe(0, |kf| kf.set("opacity", 0.0))
        .keyframe(100, |kf| kf.set("opacity", 1.0));
    assert!(!anim.is_running());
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
fn test_animation_direction_variants() {
    assert_eq!(AnimationDirection::Normal, AnimationDirection::Normal);
    assert_eq!(AnimationDirection::Reverse, AnimationDirection::Reverse);
    assert_eq!(AnimationDirection::Alternate, AnimationDirection::Alternate);
    assert_eq!(
        AnimationDirection::AlternateReverse,
        AnimationDirection::AlternateReverse
    );
}

#[test]
fn test_animation_fill_mode_default() {
    let fill = AnimationFillMode::default();
    assert_eq!(fill, AnimationFillMode::None);
}

#[test]
fn test_animation_fill_mode_variants() {
    assert_eq!(AnimationFillMode::None, AnimationFillMode::None);
    assert_eq!(AnimationFillMode::Forwards, AnimationFillMode::Forwards);
    assert_eq!(AnimationFillMode::Backwards, AnimationFillMode::Backwards);
    assert_eq!(AnimationFillMode::Both, AnimationFillMode::Both);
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
fn test_animation_group_parallel() {
    let group = AnimationGroup::parallel()
        .with_animation(KeyframeAnimation::new("a").duration(Duration::from_millis(100)))
        .with_animation(KeyframeAnimation::new("b").duration(Duration::from_millis(200)));

    assert_eq!(group.total_duration(), Duration::from_millis(200));
}

#[test]
fn test_animation_group_sequential() {
    let group = AnimationGroup::sequential()
        .with_animation(KeyframeAnimation::new("a").duration(Duration::from_millis(100)))
        .with_animation(KeyframeAnimation::new("b").duration(Duration::from_millis(200)));

    assert_eq!(group.total_duration(), Duration::from_millis(300));
}
