//! The clock a tween and a keyframe animation share: when it started, when
//! it was paused, and which state it is in

use std::time::{Duration, Instant};

use super::AnimationState;

/// Start, pause, resume and reset, and the time run so far
#[derive(Clone, Debug)]
pub(super) struct Playback {
    /// When it started, moved later by each pause so the paused time does
    /// not count as run
    pub(super) start: Option<Instant>,
    /// When it was paused, while it is
    pub(super) pause: Option<Instant>,
    pub(super) state: AnimationState,
}

impl Playback {
    pub(super) fn new() -> Self {
        Self {
            start: None,
            pause: None,
            state: AnimationState::Pending,
        }
    }

    /// Run from `at`
    pub(super) fn start_at(&mut self, at: Instant) {
        self.start = Some(at);
        self.pause = None;
        self.state = AnimationState::Running;
    }

    /// Pause a running animation; anything else stays as it is
    pub(super) fn pause(&mut self) {
        if self.state == AnimationState::Running {
            self.pause = Some(crate::utils::clock::now());
            self.state = AnimationState::Paused;
        }
    }

    /// Resume a paused animation where it stopped
    pub(super) fn resume(&mut self) {
        if self.state == AnimationState::Paused {
            if let (Some(start), Some(pause)) = (self.start, self.pause.take()) {
                let run = pause.saturating_duration_since(start);
                self.start = Some(crate::utils::clock::now() - run);
            }
            self.state = AnimationState::Running;
        }
    }

    /// Back to the state before `start`
    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    /// Whether it is running or paused
    pub(super) fn is_active(&self) -> bool {
        matches!(self.state, AnimationState::Running | AnimationState::Paused)
    }

    /// The time run since the start, which stops while paused: zero before
    /// the start
    pub(super) fn run_time(&self) -> Duration {
        let Some(start) = self.start else {
            return Duration::ZERO;
        };
        match self.pause {
            Some(pause) => pause.saturating_duration_since(start),
            None => crate::utils::clock::since(start),
        }
    }
}
