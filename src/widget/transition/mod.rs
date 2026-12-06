//! Transition and TransitionGroup widgets for declarative animations
//!
//! These widgets provide Vue/React-style declarative animation APIs
//! that automatically apply animations when widgets are added, removed,
//! or reordered.
//!
//! # Example
//!
//! ```rust
//! use revue::widget::{Animation, AnimationTransition, TransitionGroup, TransitionPhase};
//!
//! // Single element transition (exported as `AnimationTransition`;
//! // `revue::widget::Transition` is the presentation slide transition)
//! let mut content = AnimationTransition::new("Hello")
//!     .enter(Animation::fade_in().duration(300))
//!     .leave(Animation::fade_out().duration(200));
//! content.hide();
//! assert_eq!(content.phase(), TransitionPhase::Leaving);
//!
//! // A list. TransitionGroup draws its items; it does not animate them -
//! // its enter/leave/move/stagger builders are deprecated.
//! let items = vec!["Item 1", "Item 2", "Item 3"];
//! let group = TransitionGroup::new(items);
//! assert_eq!(group.len(), 3);
//! ```

mod core;
mod group;
mod helper;
mod types;

pub use types::{Animation, AnimationPreset, TransitionPhase};

// Re-export main widgets
pub use core::Transition;
pub use group::TransitionGroup;

// Re-export helper functions
pub use helper::{transition, transition_group};
