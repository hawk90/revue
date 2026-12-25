//! DOM (Document Object Model) system for widget styling
//!
//! Provides a DOM-like tree structure for CSS selector matching and style cascade.
//! Enables Textual-like CSS styling.
//!
//! # Overview
//!
//! The DOM system enables powerful CSS styling:
//!
//! ```css
//! /* Type selectors */
//! Button { background: blue; }
//!
//! /* Class selectors */
//! .primary { color: white; }
//!
//! /* ID selectors */
//! #submit { border: thick; }
//!
//! /* Pseudo-classes */
//! Button:focus { border-color: cyan; }
//! Input:disabled { opacity: 0.5; }
//!
//! /* Combinators */
//! .sidebar > Button { width: 100%; }
//! .card Button.danger { background: red; }
//! ```
//!
//! # Core Components
//!
//! | Component | Description | Use Case |
//! |-----------|-------------|----------|
//! | [`DomNode`] | DOM tree node | Widget metadata and state |
//! | [`DomId`] | Unique node identifier | Tracking nodes |
//! | [`DomRenderer`] | DOM manager | Style resolution and rendering |
//! | [`StyleResolver`] | CSS matcher | Selector matching |
//! | [`Query`] | DOM queries | Finding nodes by selector |
//!
//! # Quick Start
//!
//! ```rust
//! use revue::dom::{DomTree, Query, WidgetMeta};
//!
//! // Create DOM nodes with metadata
//! let mut dom = DomTree::new();
//! let root = dom.create_root(WidgetMeta::new("Form"));
//! let submit = dom.add_child(
//!     root,
//!     WidgetMeta::new("Button")
//!         .class("primary")
//!         .id("submit"),
//! );
//! assert_eq!(dom.get(submit).map(|node| node.widget_type()), Some("Button"));
//! assert_eq!(dom.query_one("#submit").map(|node| node.id), Some(submit));
//! ```
//!
//! # CSS Selector Support
//!
//! ## Supported Selectors
//!
//! | Selector | Example | Matches |
//! |----------|---------|---------|
//! | Type | `Button` | All Button widgets |
//! | Class | `.primary` | Widgets with class "primary" |
//! | ID | `#submit` | Widget with id "submit" |
//! | Universal | `*` | All widgets |
//! | Pseudo-class | `:hover` | Widgets in hover state |
//! | Attribute | `[disabled]`, `[id^=row]` | By `id`, `type`, `class` or a state |
//! | Descendant | `.panel Button` | Buttons inside .panel |
//! | Child | `.panel > Button` | Direct children of .panel |
//! | Adjacent sibling | `.a + .b` | .b right after .a |
//! | General sibling | `.a ~ .b` | Any .b after .a |
//! | List | `.a, .b` | Either |
//!
//! `:not()` takes one pseudo-class. `:active` and `:empty` parse but never
//! match: nothing sets those states.
//!
//! ## Selector Specificity
//!
//! Selectors are ranked by specificity (highest to lowest):
//! 1. ID selectors (`#id`)
//! 2. Class, attribute and pseudo-class selectors (`.class`, `[disabled]`, `:hover`)
//! 3. Type selectors (`Button`)
//! 4. Universal selectors (`*`)
//!
//! # DOM Queries
//!
//! ```rust
//! use revue::dom::{DomTree, Query, WidgetMeta};
//!
//! # let mut dom = DomTree::new();
//! # let form = dom.create_root(WidgetMeta::new("Form").class("primary"));
//! # dom.add_child(form, WidgetMeta::new("Button").id("submit"));
//! # dom.add_child(form, WidgetMeta::new("Button").id("cancel"));
//! // Query nodes by CSS selector
//! let results = dom.query_all(".primary Button");
//! for node in results.iter() {
//!     println!("Found button: {:?}", node.element_id());
//! }
//! assert_eq!(results.len(), 2);
//!
//! // Query single node
//! if let Some(node) = dom.query_one("#submit") {
//!     println!("Found submit button");
//!     assert_eq!(node.element_id(), Some("submit"));
//! }
//! ```
//!
//! # Widget Metadata
//!
//! ```rust
//! use revue::dom::{NodeState, WidgetMeta};
//!
//! let meta = WidgetMeta::new("Button")
//!     .id("my-button")
//!     .class("primary")
//!     .class("large");
//! assert!(meta.has_class("large"));
//!
//! // State such as `:hover` and `:focus` lives on the node, not the meta
//! let state = NodeState::new().hovered(true).focused(false);
//! assert!(state.hovered && !state.focused);
//! ```
//!
//! # Style Resolution
//!
//! The style resolution process:
//! 1. Parse CSS into stylesheet
//! 2. Match selectors to DOM nodes
//! 3. Sort the matching rules by specificity, then source order
//! 4. Start from the values inherited from the parent
//! 5. Apply declarations in order
//! 6. Merge the inline style over them
//!
//! # Performance
//!
//! - Style resolution is cached per node
//! - Selectors are indexed by id, type and class, so a node checks only the
//!   ones that could match it
//! - Dirty tracking minimizes recomputation

mod cascade;
mod node;
mod pool;
mod query;
mod renderer;
mod selector;

pub use cascade::{MatchedRule, Specificity, StyleResolver};
pub use node::{DomId, DomNode, NodeState, WidgetKey, WidgetMeta};
pub use pool::{
    buffer_pool, object_pool, string_pool, vec_pool, BufferPool, ObjectPool, PoolStats, Pooled,
    StringPool, SyncObjectPool, SyncStringPool, VecPool,
};
pub use query::{DomTree, Query, QueryResult};
pub use renderer::{styled_context, CollectSink, DomRenderer};
pub use selector::{
    parse_selector, parse_selectors, AttributeOp, AttributeSelector, Combinator, NthExpr,
    PseudoClass, Selector, SelectorPart,
};

/// Unique identifier for DOM nodes
pub type NodeId = u64;

/// Generate a unique node ID
pub fn generate_node_id() -> NodeId {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}
