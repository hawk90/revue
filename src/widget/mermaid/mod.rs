//! Mermaid-style diagram rendering in Unicode art
//!
//! Every diagram is drawn as a flowchart: nodes in a grid, joined by arrows.

mod core;
mod helpers;
mod render;
mod types;

pub use core::Diagram;
pub use helpers::{diagram, edge, flowchart, node};
pub use types::{
    ArrowStyle, DiagramColors, DiagramDirection, DiagramEdge, DiagramNode, DiagramType, NodeShape,
};

crate::impl_styled_view!(Diagram);
crate::impl_props_builders!(Diagram);
