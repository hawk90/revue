//! Tween animation support

use std::time::{Duration, Instant};

use super::{AnimationState, EasingFn};
use crate::style::animation::easing;

/// A tween animation between two values
#[derive(Clone)]
pub struct Tween {
    /// Starting value
    pub from: f32,
    /// Ending value
    pub to: f32,
    /// Animation duration
    pub duration: Duration,
    easing: EasingFn,
    start_time: Option<Instant>,
    pause_time: Option<Instant>,
    state: AnimationState,
    /// Delay before animation starts
    pub delay: Duration,
    /// Number of times to repeat (0 = no repeat)
    pub repeat: u32,
    /// Enable reverse (ping-pong) mode
    pub reverse: bool,
}

impl Tween {
    /// Create a new tween
    pub fn new(from: f32, to: f32, duration: Duration) -> Self {
        Self {
            from,
            to,
            duration,
            easing: easing::linear,
            start_time: None,
            pause_time: None,
            state: AnimationState::Pending,
            delay: Duration::ZERO,
            repeat: 0,
            reverse: false,
        }
    }

    /// Set easing function
    pub fn easing(mut self, easing: EasingFn) -> Self {
        self.easing = easing;
        self
    }

    /// Set delay before animation starts
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Set number of times to repeat (0 = no repeat)
    pub fn repeat(mut self, count: u32) -> Self {
        self.repeat = count;
        self
    }

    /// Enable reverse (ping-pong) mode
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Start the animation
    ///
    /// With reduced motion on, it completes at once at the value it would
    /// end on: `to`, or `from` when an odd number of `reverse` repeats turns
    /// it back (an endless ping-pong such as [`Animations::pulse`] rests at
    /// `from`).
    pub fn start(&mut self) {
        if crate::utils::prefers_reduced_motion() {
            self.rest();
            return;
        }
        self.start_time = Some(crate::utils::clock::now());
        self.pause_time = None;
        self.state = AnimationState::Running;
    }

    /// Pause the animation
    pub fn pause(&mut self) {
        if self.state == AnimationState::Running {
            self.pause_time = Some(crate::utils::clock::now());
            self.state = AnimationState::Paused;
        }
    }

    /// Resume the animation
    pub fn resume(&mut self) {
        if self.state == AnimationState::Paused {
            if let (Some(start), Some(pause)) = (self.start_time, self.pause_time) {
                // Calculate how long the animation ran before pause
                let elapsed_before_pause = pause.duration_since(start);
                // Set new start time so elapsed time matches what it was at pause
                self.start_time = Some(crate::utils::clock::now() - elapsed_before_pause);
            }
            self.pause_time = None;
            self.state = AnimationState::Running;
        }
    }

    /// Reset the animation
    pub fn reset(&mut self) {
        self.start_time = None;
        self.pause_time = None;
        self.state = AnimationState::Pending;
    }

    /// Get current animation state
    pub fn state(&self) -> AnimationState {
        self.state
    }

    /// Check if animation is running
    pub fn is_running(&self) -> bool {
        self.state == AnimationState::Running
    }

    /// Check if animation is completed
    ///
    /// Also true while reduced motion stops it.
    pub fn is_completed(&self) -> bool {
        self.state == AnimationState::Completed || self.stopped_by_reduced_motion()
    }

    /// Complete without moving, at the value the last repeat ends on
    fn rest(&mut self) {
        self.pause_time = None;
        self.state = AnimationState::Completed;
    }

    /// Whether run `run` (0 is the first, then each repeat) goes back from
    /// `to` to `from`
    fn is_backward(&self, run: u64) -> bool {
        self.reverse && run % 2 == 1
    }

    /// The value the last run ends on
    fn end_value(&self) -> f32 {
        if self.is_backward(u64::from(self.repeat)) {
            self.from
        } else {
            self.to
        }
    }

    /// The run the time since `start` falls in, how far through it (0 to 1),
    /// and whether the last run is over. The start stays fixed, so the delay
    /// is waited once and the time past each run's end carries on into the
    /// next. A zero duration is over at once.
    fn position(&self, start: Instant) -> (u64, f32, bool) {
        let Some(active) = self.elapsed_since(start).checked_sub(self.delay) else {
            return (0, 0.0, false);
        };
        let runs = u64::from(self.repeat) + 1;
        if self.duration.is_zero() {
            return (runs - 1, 1.0, true);
        }
        let (cycles, into) = super::cycles(active, self.duration);
        if cycles >= u128::from(runs) {
            return (runs - 1, 1.0, true);
        }
        // Below `runs`, so it fits
        (cycles as u64, into, false)
    }

    /// Whether reduced motion stops this running or paused tween
    fn stopped_by_reduced_motion(&self) -> bool {
        matches!(self.state, AnimationState::Running | AnimationState::Paused)
            && crate::utils::prefers_reduced_motion()
    }

    /// Update and get current value
    ///
    /// With reduced motion turned on while it runs, it completes here.
    pub fn value(&mut self) -> f32 {
        if self.stopped_by_reduced_motion() {
            self.rest();
        }

        match self.state {
            AnimationState::Pending => return self.from,
            AnimationState::Completed => return self.end_value(),
            AnimationState::Running | AnimationState::Paused => {}
        }
        let Some(start) = self.start_time else {
            return self.from;
        };

        let (run, progress, over) = self.position(start);
        if over {
            // A paused tween holds where it stopped, so it finishes nothing
            if self.state == AnimationState::Running {
                self.state = AnimationState::Completed;
            }
            return self.end_value();
        }

        let eased = (self.easing)(progress);
        if self.is_backward(run) {
            self.to + (self.from - self.to) * eased
        } else {
            self.from + (self.to - self.from) * eased
        }
    }

    /// The time run since `start`, which stops while paused
    fn elapsed_since(&self, start: Instant) -> Duration {
        match self.pause_time {
            Some(pause) => pause.saturating_duration_since(start),
            None => crate::utils::clock::since(start),
        }
    }

    /// Get progress (0.0 - 1.0) through the current run
    ///
    /// 1.0 once completed, and while reduced motion is on.
    pub fn progress(&self) -> f32 {
        if self.state == AnimationState::Completed || self.stopped_by_reduced_motion() {
            return 1.0;
        }
        let Some(start) = self.start_time else {
            return 0.0;
        };
        let (_, progress, over) = self.position(start);
        if over {
            1.0
        } else {
            progress
        }
    }
}

impl Default for Tween {
    fn default() -> Self {
        Self::new(0.0, 1.0, Duration::from_millis(300))
    }
}

/// Animation preset
#[derive(Clone)]
pub struct Animation {
    /// Animation name
    pub name: String,
    /// Keyframes
    pub tweens: Vec<Tween>,
}

impl Animation {
    /// Create a new animation
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tweens: Vec::new(),
        }
    }

    /// Add a tween
    pub fn tween(mut self, tween: Tween) -> Self {
        self.tweens.push(tween);
        self
    }

    /// Start all tweens
    pub fn start(&mut self) {
        for tween in &mut self.tweens {
            tween.start();
        }
    }

    /// Pause all tweens
    pub fn pause(&mut self) {
        for tween in &mut self.tweens {
            tween.pause();
        }
    }

    /// Resume all tweens
    pub fn resume(&mut self) {
        for tween in &mut self.tweens {
            tween.resume();
        }
    }

    /// Reset all tweens
    pub fn reset(&mut self) {
        for tween in &mut self.tweens {
            tween.reset();
        }
    }

    /// Check if all tweens are completed
    pub fn is_completed(&self) -> bool {
        self.tweens.iter().all(|t| t.is_completed())
    }
}

/// Common animation presets
pub struct Animations;

impl Animations {
    /// Fade in animation
    pub fn fade_in(duration: Duration) -> Tween {
        Tween::new(0.0, 1.0, duration).easing(easing::ease_out)
    }

    /// Fade out animation
    pub fn fade_out(duration: Duration) -> Tween {
        Tween::new(1.0, 0.0, duration).easing(easing::ease_in)
    }

    /// Slide in from left
    pub fn slide_in_left(distance: f32, duration: Duration) -> Tween {
        Tween::new(-distance, 0.0, duration).easing(easing::ease_out_cubic)
    }

    /// Slide in from right
    pub fn slide_in_right(distance: f32, duration: Duration) -> Tween {
        Tween::new(distance, 0.0, duration).easing(easing::ease_out_cubic)
    }

    /// Scale up
    pub fn scale_up(duration: Duration) -> Tween {
        Tween::new(0.0, 1.0, duration).easing(easing::back_out)
    }

    /// Bounce
    pub fn bounce(duration: Duration) -> Tween {
        Tween::new(0.0, 1.0, duration).easing(easing::bounce_out)
    }

    /// Pulse (repeating scale)
    pub fn pulse(duration: Duration) -> Tween {
        Tween::new(1.0, 1.2, duration)
            .easing(easing::ease_in_out)
            .reverse(true)
            .repeat(u32::MAX)
    }
}
