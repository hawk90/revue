//! Animation system with easing and tweening

pub mod easing;

mod choreographer;
mod group;
mod keyframe;
mod playback;
mod presets;
mod stagger;
mod tween;

// Re-exports
pub use choreographer::Choreographer;
pub use group::{AnimationGroup, GroupMode};
pub use keyframe::{AnimationDirection, AnimationFillMode, CssKeyframe, KeyframeAnimation};
pub use presets::widget_animations;
pub use stagger::Stagger;
pub use tween::{Animation, Animations, Tween};

// Public types
/// Easing function type
pub type EasingFn = fn(f32) -> f32;

/// Animation state
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationState {
    /// Not started
    Pending,
    /// Currently running
    Running,
    /// Paused
    Paused,
    /// Finished
    Completed,
}

/// How many whole `period`s fit in `elapsed`, and how far into the next one
/// (0 to 1), in whole nanoseconds so that an end falling on a time is reached
/// there. `period` is not zero.
pub(crate) fn cycles(elapsed: std::time::Duration, period: std::time::Duration) -> (u128, f32) {
    let (elapsed, period) = (elapsed.as_nanos(), period.as_nanos());
    let into = (elapsed % period) as f64 / period as f64;
    (elapsed / period, into as f32)
}
