#![allow(clippy::needless_range_loop)]
//! Streamline Chart Widget (Stream Graph / ThemeRiver)
//!
//! A stacked area chart with smooth, flowing layers that shows how multiple
//! categories contribute to a total over time. Also known as stream graph
//! or ThemeRiver visualization.
//!
//! # Features
//!
//! - Multiple stacked layers with smooth transitions
//! - Various baseline modes (zero, symmetric, weighted)
//! - Automatic color assignment for layers
//! - Labels for each stream
//!
//! # Example
//!
//! ```rust
//! use revue::widget::{streamline, StreamBaseline, StreamLayer};
//!
//! let chart = streamline()
//!     .layer(StreamLayer::new("Sales").data(vec![10.0, 20.0, 15.0, 25.0]))
//!     .layer(StreamLayer::new("Marketing").data(vec![5.0, 8.0, 12.0, 10.0]))
//!     .baseline(StreamBaseline::Symmetric);
//!
//! // Symmetric: the stack is centered on zero at every point
//! let stacks = chart.compute_stacks();
//! for i in 0..4 {
//!     let (bottom, top) = (stacks[0][i].0, stacks[1][i].1);
//!     assert_eq!(bottom, -top);
//! }
//! ```

mod core;
mod helpers;
mod stack;
mod types;
mod view;

pub use core::Streamline;
pub use helpers::{
    genre_stream, resource_stream, streamline, streamline_with_data, traffic_stream,
};
pub use types::{StreamBaseline, StreamLayer, StreamOrder};

// Builder, color and stacking tests that read the fields directly
#[cfg(test)]
mod tests;

crate::impl_styled_view!(Streamline);
crate::impl_props_builders!(Streamline);
