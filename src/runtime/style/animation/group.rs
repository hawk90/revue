//! Animation group support for coordinating multiple animations

use std::time::{Duration, Instant};

use super::{AnimationState, KeyframeAnimation};

/// Mode for animation group execution
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GroupMode {
    /// Run all animations simultaneously
    #[default]
    Parallel,
    /// Run animations one after another
    Sequential,
}

/// Group of animations that can run in parallel or sequence
#[derive(Clone)]
pub struct AnimationGroup {
    animations: Vec<KeyframeAnimation>,
    mode: GroupMode,
    state: AnimationState,
    start_time: Option<Instant>,
}

impl AnimationGroup {
    /// Create a parallel animation group
    pub fn parallel() -> Self {
        Self {
            animations: Vec::new(),
            mode: GroupMode::Parallel,
            state: AnimationState::Pending,
            start_time: None,
        }
    }

    /// Create a sequential animation group
    pub fn sequential() -> Self {
        Self {
            animations: Vec::new(),
            mode: GroupMode::Sequential,
            state: AnimationState::Pending,
            start_time: None,
        }
    }

    /// Add an animation to the group
    pub fn with_animation(mut self, animation: KeyframeAnimation) -> Self {
        self.animations.push(animation);
        self
    }

    /// Get total duration of the group: each animation's delay and every
    /// iteration of it
    ///
    /// `Duration::MAX` when an animation runs forever (`iterations(0)`), or
    /// when the total is longer than a `Duration` holds.
    pub fn total_duration(&self) -> Duration {
        let mut lengths = self
            .animations
            .iter()
            .map(|a| a.active_length().unwrap_or(Duration::MAX));
        match self.mode {
            GroupMode::Parallel => lengths.max().unwrap_or(Duration::ZERO),
            GroupMode::Sequential => lengths
                .try_fold(Duration::ZERO, Duration::checked_add)
                .unwrap_or(Duration::MAX),
        }
    }

    /// Start all animations
    pub fn start(&mut self) {
        self.start_time = Some(crate::utils::clock::now());
        self.state = AnimationState::Running;

        match self.mode {
            GroupMode::Parallel => {
                for anim in &mut self.animations {
                    anim.start();
                }
            }
            GroupMode::Sequential => {
                // Start only the first animation; others will be started as
                // they complete. Each is reset first: `update` chains only a
                // pending one, and a restart finds them completed
                for anim in &mut self.animations {
                    anim.reset();
                }
                if let Some(first) = self.animations.first_mut() {
                    first.start();
                }
            }
        }
    }

    /// Advance the animations, and complete once all of them have
    ///
    /// A sequential group starts each animation at the instant the one before
    /// it ended, however late this is called, so no gap adds up between them.
    pub fn update(&mut self) {
        if self.state != AnimationState::Running {
            return;
        }

        match self.mode {
            GroupMode::Parallel => {
                for anim in &mut self.animations {
                    anim.update();
                }
            }
            GroupMode::Sequential => {
                for i in 0..self.animations.len() {
                    if i > 0
                        && self.animations[i].state() == AnimationState::Pending
                        && self.animations[i - 1].is_completed()
                    {
                        let at = self.animations[i - 1]
                            .end_time()
                            .unwrap_or_else(crate::utils::clock::now);
                        self.animations[i].start_at(at);
                    }
                    self.animations[i].update();
                    if !self.animations[i].is_completed() {
                        break;
                    }
                }
            }
        }

        if self.animations.iter().all(|a| a.is_completed()) {
            self.state = AnimationState::Completed;
        }
    }

    /// Check if all animations are completed
    pub fn is_completed(&self) -> bool {
        self.state == AnimationState::Completed
    }

    /// Get mutable reference to animations
    pub fn animations_mut(&mut self) -> &mut [KeyframeAnimation] {
        &mut self.animations
    }
}
