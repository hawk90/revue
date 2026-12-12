//! Pre-built animations for common widget effects

use std::time::Duration;

use super::{AnimationFillMode, EasingFn, KeyframeAnimation};
use crate::style::animation::easing;

/// A preset that moves `property` over `values` (from, to) while it fades in
/// from 0 to 1, and holds the end
fn enter(
    name: &str,
    property: &str,
    values: (f32, f32),
    duration_ms: u64,
    easing: EasingFn,
) -> KeyframeAnimation {
    fade_move(name, property, values, (0.0, 1.0), duration_ms, easing)
}

/// A preset that moves `property` over `values` (from, to) while it fades out
/// from 1 to 0, and holds the end
fn exit(
    name: &str,
    property: &str,
    values: (f32, f32),
    duration_ms: u64,
    easing: EasingFn,
) -> KeyframeAnimation {
    fade_move(name, property, values, (1.0, 0.0), duration_ms, easing)
}

fn fade_move(
    name: &str,
    property: &str,
    (from, to): (f32, f32),
    (opacity_from, opacity_to): (f32, f32),
    duration_ms: u64,
    easing: EasingFn,
) -> KeyframeAnimation {
    KeyframeAnimation::new(name)
        .keyframe(0, |kf| kf.set(property, from).set("opacity", opacity_from))
        .keyframe(100, |kf| kf.set(property, to).set("opacity", opacity_to))
        .duration(Duration::from_millis(duration_ms))
        .easing(easing)
        .fill_mode(AnimationFillMode::Forwards)
}

/// Pre-built animations for common widget effects
pub mod widget_animations {
    use super::*;

    /// Fade in animation
    pub fn fade_in(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("fade-in")
            .keyframe(0, |kf| kf.set("opacity", 0.0))
            .keyframe(100, |kf| kf.set("opacity", 1.0))
            .duration(Duration::from_millis(duration_ms))
            .easing(easing::ease_out)
            .fill_mode(AnimationFillMode::Forwards)
    }

    /// Fade out animation
    pub fn fade_out(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("fade-out")
            .keyframe(0, |kf| kf.set("opacity", 1.0))
            .keyframe(100, |kf| kf.set("opacity", 0.0))
            .duration(Duration::from_millis(duration_ms))
            .easing(easing::ease_in)
            .fill_mode(AnimationFillMode::Forwards)
    }

    /// Slide in from left
    pub fn slide_in_left(distance: f32, duration_ms: u64) -> KeyframeAnimation {
        enter(
            "slide-in-left",
            "x",
            (-distance, 0.0),
            duration_ms,
            easing::ease_out_cubic,
        )
    }

    /// Slide in from right
    pub fn slide_in_right(distance: f32, duration_ms: u64) -> KeyframeAnimation {
        enter(
            "slide-in-right",
            "x",
            (distance, 0.0),
            duration_ms,
            easing::ease_out_cubic,
        )
    }

    /// Slide in from top
    pub fn slide_in_top(distance: f32, duration_ms: u64) -> KeyframeAnimation {
        enter(
            "slide-in-top",
            "y",
            (-distance, 0.0),
            duration_ms,
            easing::ease_out_cubic,
        )
    }

    /// Slide in from bottom
    pub fn slide_in_bottom(distance: f32, duration_ms: u64) -> KeyframeAnimation {
        enter(
            "slide-in-bottom",
            "y",
            (distance, 0.0),
            duration_ms,
            easing::ease_out_cubic,
        )
    }

    /// Scale up (zoom in)
    pub fn scale_up(duration_ms: u64) -> KeyframeAnimation {
        enter(
            "scale-up",
            "scale",
            (0.0, 1.0),
            duration_ms,
            easing::back_out,
        )
    }

    /// Scale down (zoom out)
    pub fn scale_down(duration_ms: u64) -> KeyframeAnimation {
        exit(
            "scale-down",
            "scale",
            (1.0, 0.0),
            duration_ms,
            easing::ease_in,
        )
    }

    /// Bounce animation
    pub fn bounce(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("bounce")
            .keyframe(0, |kf| kf.set("y", 0.0))
            .keyframe(50, |kf| kf.set("y", -10.0))
            .keyframe(100, |kf| kf.set("y", 0.0))
            .duration(Duration::from_millis(duration_ms))
            .easing(easing::bounce_out)
    }

    /// Shake animation (for errors)
    pub fn shake(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("shake")
            .keyframe(0, |kf| kf.set("x", 0.0))
            .keyframe(25, |kf| kf.set("x", -5.0))
            .keyframe(50, |kf| kf.set("x", 5.0))
            .keyframe(75, |kf| kf.set("x", -5.0))
            .keyframe(100, |kf| kf.set("x", 0.0))
            .duration(Duration::from_millis(duration_ms))
            .fill_mode(AnimationFillMode::Forwards)
    }

    /// Pulse animation (repeating)
    pub fn pulse(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("pulse")
            .keyframe(0, |kf| kf.set("scale", 1.0))
            .keyframe(50, |kf| kf.set("scale", 1.1))
            .keyframe(100, |kf| kf.set("scale", 1.0))
            .duration(Duration::from_millis(duration_ms))
            .infinite()
    }

    /// Blink animation (repeating)
    pub fn blink(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("blink")
            .keyframe(0, |kf| kf.set("opacity", 1.0))
            .keyframe(50, |kf| kf.set("opacity", 0.0))
            .keyframe(100, |kf| kf.set("opacity", 1.0))
            .duration(Duration::from_millis(duration_ms))
            .infinite()
    }

    /// Spin animation (repeating)
    pub fn spin(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("spin")
            .keyframe(0, |kf| kf.set("rotation", 0.0))
            .keyframe(100, |kf| kf.set("rotation", 360.0))
            .duration(Duration::from_millis(duration_ms))
            .infinite()
    }

    /// Typing cursor blink
    pub fn cursor_blink() -> KeyframeAnimation {
        KeyframeAnimation::new("cursor-blink")
            .keyframe(0, |kf| kf.set("opacity", 1.0))
            .keyframe(50, |kf| kf.set("opacity", 0.0))
            .keyframe(100, |kf| kf.set("opacity", 1.0))
            .duration(Duration::from_millis(1000))
            .infinite()
    }

    /// Toast notification entrance
    pub fn toast_enter() -> KeyframeAnimation {
        enter("toast-enter", "y", (20.0, 0.0), 200, easing::ease_out_cubic)
    }

    /// Toast notification exit
    pub fn toast_exit() -> KeyframeAnimation {
        exit("toast-exit", "y", (0.0, -20.0), 200, easing::ease_in)
    }

    /// Modal dialog entrance
    pub fn modal_enter() -> KeyframeAnimation {
        enter("modal-enter", "scale", (0.9, 1.0), 200, easing::ease_out)
    }

    /// Modal dialog exit
    pub fn modal_exit() -> KeyframeAnimation {
        exit("modal-exit", "scale", (1.0, 0.95), 150, easing::ease_in)
    }

    /// Progress bar shimmer effect
    pub fn shimmer(duration_ms: u64) -> KeyframeAnimation {
        KeyframeAnimation::new("shimmer")
            .keyframe(0, |kf| kf.set("x", -100.0))
            .keyframe(100, |kf| kf.set("x", 100.0))
            .duration(Duration::from_millis(duration_ms))
            .infinite()
    }
}
