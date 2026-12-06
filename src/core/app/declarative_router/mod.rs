//! Declarative router module
//!
//! Wraps the existing `Router` with route-to-view mapping, reactive state, and a `Link` widget.
//!
//! # Example
//!
//! ```rust
//! use revue::core::app::declarative_router::*;
//! use revue::prelude::*;
//! use revue::testing::TestApp;
//!
//! let mut router = DeclarativeRouter::new()
//!     .route("/", "home", |_ctx, render_ctx| {
//!         // render home view
//!         Text::new("Home").render(render_ctx);
//!     })
//!     .route("/users/:id", "user", |ctx, render_ctx| {
//!         let user_id = ctx.params.get("id").unwrap();
//!         // render user view
//!         Text::new(format!("User {user_id}")).render(render_ctx);
//!     })
//!     .fallback(|_ctx, render_ctx| {
//!         // render 404
//!         Text::new("Not found").render(render_ctx);
//!     });
//!
//! router.push("/users/42");
//! assert_eq!(router.param("id"), Some("42"));
//!
//! // The router is a view: it renders the current route
//! assert!(TestApp::new(router).contains("User 42"));
//! ```

pub mod core;
pub mod hooks;
pub mod link;
pub mod types;

pub use self::core::{declarative_router, DeclarativeRouter};
pub use hooks::{is_active, use_param, use_params, use_path, use_route};
pub use link::{link, Link};
pub use types::{ReactiveRouteState, RouteContext, RouteRenderer};
