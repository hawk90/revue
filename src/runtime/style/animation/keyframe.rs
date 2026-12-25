//! CSS @keyframes style animation support

use std::collections::HashMap;
use std::time::{Duration, Instant};

use super::playback::Playback;
use super::{AnimationState, EasingFn};
use crate::style::animation::easing;

/// A single keyframe in a CSS-style animation
#[derive(Clone, Debug, Default)]
pub struct CssKeyframe {
    /// Percentage (0-100)
    pub percent: u8,
    /// Property values at this keyframe
    pub properties: HashMap<String, f32>,
}

impl CssKeyframe {
    /// Create a new keyframe at the given percentage
    pub fn new(percent: u8) -> Self {
        Self {
            percent: percent.min(100),
            properties: HashMap::new(),
        }
    }

    /// Set a property value
    pub fn set(mut self, property: &str, value: f32) -> Self {
        self.properties.insert(property.to_string(), value);
        self
    }

    /// Get a property value
    pub fn get(&self, property: &str) -> Option<f32> {
        self.properties.get(property).copied()
    }
}

/// Animation direction
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AnimationDirection {
    /// Normal direction (0% to 100%)
    #[default]
    Normal,
    /// Reverse direction (100% to 0%)
    Reverse,
    /// Alternate direction each iteration
    Alternate,
    /// Alternate, starting in reverse
    AlternateReverse,
}

/// Animation fill mode: whether the animation applies during its delay and
/// after its end
///
/// [`KeyframeAnimation::get_if_in_effect`] follows it, as CSS does.
/// [`KeyframeAnimation::get`] does not: it always gives the frame the first
/// iteration starts on before the start, and the frame the last one ends on
/// after the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AnimationFillMode {
    /// Applies only while it runs: not during the delay or after the end
    #[default]
    None,
    /// Keeps the frame the last iteration ends on after the end
    Forwards,
    /// Applies the frame the first iteration starts on during the delay
    Backwards,
    /// Both forwards and backwards
    Both,
}

/// CSS @keyframes style animation
///
/// Supports percentage-based keyframes with property interpolation.
///
/// # Example
///
/// ```rust
/// use revue::style::{easing, KeyframeAnimation};
/// use revue::testing::MockTime;
/// use std::time::Duration;
///
/// # let time = MockTime::new();
/// # let _clock = time.install(); // the animation reads this clock
/// let mut anim = KeyframeAnimation::new("fade-slide")
///     .keyframe(0, |kf| kf.set("opacity", 0.0).set("x", -20.0))
///     .keyframe(50, |kf| kf.set("opacity", 1.0).set("x", 10.0))
///     .keyframe(100, |kf| kf.set("opacity", 1.0).set("x", 0.0))
///     .duration(Duration::from_millis(500))
///     .easing(easing::ease_out);
///
/// anim.start();
/// // In render loop:
/// let opacity = anim.get("opacity");
/// let x = anim.get("x");
/// assert_eq!((opacity, x), (0.0, -20.0));
///
/// time.advance(Duration::from_millis(500));
/// assert_eq!((anim.get("opacity"), anim.get("x")), (1.0, 0.0));
/// ```
#[derive(Clone)]
pub struct KeyframeAnimation {
    /// Animation name
    name: String,
    /// Keyframes sorted by percentage
    keyframes: Vec<CssKeyframe>,
    /// Duration of one iteration
    pub duration: Duration,
    /// Delay before starting
    pub delay: Duration,
    /// Easing function
    easing: Curve,
    /// Start time, pause time and state
    playback: Playback,
    /// Number of iterations (0 = infinite)
    pub iterations: u32,
    /// Direction (normal, reverse, alternate)
    pub direction: AnimationDirection,
    /// Fill mode (forwards, backwards, both, none)
    pub fill_mode: AnimationFillMode,
}

/// The easing of a [`KeyframeAnimation`]. A plain `fn` cannot carry the control
/// points of a curve.
#[derive(Clone, Copy)]
enum Curve {
    Function(EasingFn),
    CubicBezier(f32, f32, f32, f32),
}

impl KeyframeAnimation {
    /// Create a new keyframe animation
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            keyframes: Vec::new(),
            duration: Duration::from_millis(300),
            delay: Duration::ZERO,
            easing: Curve::Function(easing::linear),
            playback: Playback::new(),
            iterations: 1,
            direction: AnimationDirection::Normal,
            fill_mode: AnimationFillMode::None,
        }
    }

    /// Add a keyframe at the given percentage
    pub fn keyframe(mut self, percent: u8, f: impl FnOnce(CssKeyframe) -> CssKeyframe) -> Self {
        let kf = f(CssKeyframe::new(percent));
        self.keyframes.push(kf);
        self.keyframes.sort_by_key(|k| k.percent);
        self
    }

    /// Set duration
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Set delay
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Set easing function
    pub fn easing(mut self, easing: EasingFn) -> Self {
        self.easing = Curve::Function(easing);
        self
    }

    /// Set a CSS `cubic-bezier` easing
    ///
    /// x1 and x2 are limited to 0..=1. y1 and y2 are not, which is how a curve
    /// overshoots; values past either end stay at the first or last keyframe.
    pub fn cubic_bezier(mut self, x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        self.easing = Curve::CubicBezier(x1, y1, x2, y2);
        self
    }

    /// Set number of iterations (0 = infinite)
    pub fn iterations(mut self, n: u32) -> Self {
        self.iterations = n;
        self
    }

    /// Set to loop infinitely
    pub fn infinite(mut self) -> Self {
        self.iterations = 0;
        self
    }

    /// Set direction
    pub fn direction(mut self, direction: AnimationDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Set fill mode
    pub fn fill_mode(mut self, fill_mode: AnimationFillMode) -> Self {
        self.fill_mode = fill_mode;
        self
    }

    /// Get animation name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Start the animation
    ///
    /// With reduced motion on, it completes at once without moving: with
    /// fill `Forwards` or `Both` it holds the frame its last iteration ends
    /// on, otherwise the frame its first iteration starts on (for `Normal`,
    /// the last and the first keyframe).
    pub fn start(&mut self) {
        self.start_at(crate::utils::clock::now());
    }

    /// Start as if at `at`, so a group can chain animations without a gap
    pub(crate) fn start_at(&mut self, at: Instant) {
        if crate::utils::prefers_reduced_motion() {
            self.rest();
            return;
        }

        self.playback.start_at(at);
        self.update();
    }

    /// Complete without moving, for reduced motion
    fn rest(&mut self) {
        self.playback.reset();
        self.playback.state = AnimationState::Completed;
    }

    /// When the last iteration ends: `None` before it starts, while it runs
    /// forever, and after reduced motion rested it
    pub(crate) fn end_time(&self) -> Option<Instant> {
        if self.playback.pause.is_some() {
            return None;
        }
        self.playback.start?.checked_add(self.active_length()?)
    }

    /// The delay and every iteration: `None` when it runs forever, or is
    /// longer than a `Duration` holds
    pub(crate) fn active_length(&self) -> Option<Duration> {
        if self.iterations == 0 {
            return None;
        }
        self.delay
            .checked_add(self.duration.checked_mul(self.iterations)?)
    }

    /// Pause the animation
    pub fn pause(&mut self) {
        self.playback.pause();
    }

    /// Resume the animation
    pub fn resume(&mut self) {
        self.playback.resume();
    }

    /// Reset the animation
    pub fn reset(&mut self) {
        self.playback.reset();
    }

    /// Check if animation is running
    pub fn is_running(&self) -> bool {
        self.playback.state == AnimationState::Running
    }

    /// Check if animation is completed
    pub fn is_completed(&self) -> bool {
        self.playback.state == AnimationState::Completed
    }

    /// Get current state
    pub fn state(&self) -> AnimationState {
        self.playback.state
    }

    /// Get current progress (0.0 to 1.0) through the current iteration
    ///
    /// Once reduced motion ended it, this is where [`get`](Self::get) reads:
    /// 1.0 with a forwards fill, 0.0 without.
    pub fn progress(&self) -> f32 {
        self.position().1
    }

    /// The index of the last iteration (the first, when it runs forever)
    fn last_iteration(&self) -> u32 {
        self.iterations.max(1) - 1
    }

    /// The iteration `run` falls in, how far through it (0 to 1), and
    /// whether the last one is over. The start time stays fixed, so the delay
    /// is waited once, and the time past each iteration's end carries on into
    /// the next. A zero duration is over at once.
    fn position_at(&self, run: Duration) -> (u32, f32, bool) {
        let Some(active) = run.checked_sub(self.delay) else {
            return (0, 0.0, false);
        };
        let ended = (self.last_iteration(), 1.0, true);
        if self.duration.is_zero() {
            return ended;
        }
        // In whole nanoseconds, so an end that falls on a time is reached
        // there (0.3 s / 0.1 s is not 3 in floating point)
        let (cycles, into) = super::cycles(active, self.duration);
        if self.iterations > 0 && cycles >= u128::from(self.iterations) {
            return ended;
        }
        // Saturates: an endless run past u32::MAX iterations keeps its
        // parity wrong only after centuries
        let iteration = u32::try_from(cycles).unwrap_or(u32::MAX);
        (iteration, into, false)
    }

    /// The iteration and how far through it, in the current state
    fn position(&self) -> (u32, f32) {
        match self.playback.state {
            AnimationState::Pending => (0, 0.0),
            AnimationState::Running | AnimationState::Paused => {
                let (iteration, progress, _) = self.position_at(self.playback.run_time());
                (iteration, progress)
            }
            AnimationState::Completed => {
                // Rested for reduced motion without a forwards fill: the frame
                // the first iteration starts on
                let rested = self.playback.start.is_none();
                let fills_forwards = matches!(
                    self.fill_mode,
                    AnimationFillMode::Forwards | AnimationFillMode::Both
                );
                if rested && !fills_forwards {
                    (0, 0.0)
                } else {
                    (self.last_iteration(), 1.0)
                }
            }
        }
    }

    /// Whether `iteration` runs from 100% to 0%
    fn is_reverse(&self, iteration: u32) -> bool {
        match self.direction {
            AnimationDirection::Normal => false,
            AnimationDirection::Reverse => true,
            AnimationDirection::Alternate => iteration % 2 == 1,
            AnimationDirection::AlternateReverse => iteration.is_multiple_of(2),
        }
    }

    /// Get current value for a property
    ///
    /// Before the start and during the delay this is the frame the first
    /// iteration starts on, and after the end the frame the last one ends on,
    /// whatever the fill mode. Each property is interpolated between the
    /// keyframes that set it, and holds the first or last of them outside
    /// those; keyframes at the same percent merge, the later one winning.
    /// A property no keyframe sets gives 0. To leave
    /// the property at its own value where CSS would, use
    /// [`get_if_in_effect`](Self::get_if_in_effect).
    pub fn get(&mut self, property: &str) -> f32 {
        self.update();

        if self.keyframes.is_empty() {
            return 0.0;
        }

        self.value_at(property, self.percent())
    }

    /// Where the keyframes are read, from 0 to 100: the eased progress
    /// through the current iteration, turned around for a reverse one.
    /// Before the start and during the delay this is the frame the first
    /// iteration starts on, after the end the frame the last one ends on:
    /// the backwards and forwards fills, which follow the direction
    fn percent(&self) -> f32 {
        let (iteration, progress) = self.position();
        let t = match self.easing {
            Curve::Function(easing) => easing(progress),
            Curve::CubicBezier(x1, y1, x2, y2) => {
                crate::style::transition::cubic_bezier(x1, y1, x2, y2, progress)
            }
        };
        let directed = if self.is_reverse(iteration) {
            1.0 - t
        } else {
            t
        };
        directed * 100.0
    }

    /// `property` at `percent`, between the keyframes on either side that
    /// set it, as in CSS. Of keyframes at the same percent the later one
    /// wins. Before the first keyframe that sets it and after the last, the
    /// property holds that keyframe's value; a property no keyframe sets
    /// gives 0
    fn value_at(&self, property: &str, percent: f32) -> f32 {
        let mut prev: Option<(f32, f32)> = None;
        let mut next: Option<(f32, f32)> = None;
        for kf in &self.keyframes {
            let Some(value) = kf.get(property) else {
                continue;
            };
            let at = kf.percent as f32;
            if at <= percent {
                prev = Some((at, value));
            }
            // The keyframes are sorted, so the first percent past `percent`
            // is the next one; a later keyframe at that percent replaces it
            if at >= percent && next.is_none_or(|(next_at, _)| next_at == at) {
                next = Some((at, value));
            }
        }

        match (prev, next) {
            (Some((prev_at, prev_val)), Some((next_at, next_val))) if next_at > prev_at => {
                let local_t = (percent - prev_at) / (next_at - prev_at);
                prev_val + (next_val - prev_val) * local_t
            }
            (Some((_, value)), _) | (None, Some((_, value))) => value,
            (None, None) => 0.0,
        }
    }

    /// The value for a property while the animation applies to it, as in
    /// CSS: `None` before `start`, during the delay without a backwards fill,
    /// after the end without a forwards fill, and for a property no keyframe
    /// sets. Then the property keeps its own value.
    ///
    /// The value is the one [`get`](Self::get) gives. Reduced motion ends the
    /// animation at once, so it applies after that only with a forwards fill.
    ///
    /// ```
    /// use revue::style::{AnimationFillMode, KeyframeAnimation};
    ///
    /// let mut fade = KeyframeAnimation::new("fade")
    ///     .keyframe(0, |k| k.set("opacity", 0.0))
    ///     .keyframe(100, |k| k.set("opacity", 1.0));
    /// assert_eq!(fade.get_if_in_effect("opacity"), None); // not started
    /// let opacity = fade.get_if_in_effect("opacity").unwrap_or(1.0);
    /// # assert_eq!(opacity, 1.0);
    /// ```
    pub fn get_if_in_effect(&mut self, property: &str) -> Option<f32> {
        self.update();
        if !self.keyframes.iter().any(|k| k.get(property).is_some()) {
            return None;
        }
        let fills =
            |a: AnimationFillMode| self.fill_mode == a || self.fill_mode == AnimationFillMode::Both;
        let applies = match self.playback.state {
            AnimationState::Pending => false,
            AnimationState::Running | AnimationState::Paused => {
                self.playback.run_time() >= self.delay || fills(AnimationFillMode::Backwards)
            }
            AnimationState::Completed => fills(AnimationFillMode::Forwards),
        };
        applies.then(|| self.get(property))
    }

    /// Update animation state: complete it once its last iteration is over
    pub(crate) fn update(&mut self) {
        // Reduced motion turned on while it ran: it stops as if started now
        if self.playback.is_active() && crate::utils::prefers_reduced_motion() {
            self.rest();
            return;
        }
        if self.playback.state == AnimationState::Running
            && self.position_at(self.playback.run_time()).2
        {
            self.playback.state = AnimationState::Completed;
        }
    }
}
