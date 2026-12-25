//! Custom Event Dispatching System
//!
//! Provides a type-safe, extensible event system for user-defined events.
//!
//! # Features
//!
//! - Any type that implements [`CustomEvent`] is an event
//! - Type-safe event dispatching
//! - Capture handlers, then target handlers
//! - Event metadata (timestamp, source)
//! - Event cancellation
//! - Priority levels
//!
//! # Example
//!
//! ```rust
//! use revue::event::custom::*;
//!
//! // Define a custom event
//! struct ChatMessage {
//!     user: String,
//!     text: String,
//! }
//!
//! impl CustomEvent for ChatMessage {
//!     fn event_type() -> &'static str { "chat_message" }
//! }
//!
//! // Create dispatcher and register handler
//! let mut dispatcher = EventDispatcher::new();
//!
//! dispatcher.on::<ChatMessage>(|event, _meta| {
//!     println!("{}: {}", event.user, event.text);
//!     EventResponse::Handled
//! });
//!
//! // Dispatch event
//! let result = dispatcher.dispatch(ChatMessage {
//!     user: "Alice".to_string(),
//!     text: "Hello!".to_string(),
//! });
//! assert_eq!(result.handler_count, 1);
//! assert!(!result.cancelled);
//! ```

mod bus;
mod dispatcher;
mod events;
mod handler;
mod response;
mod result;
mod types;

pub use bus::{CustomEventBus, EventRecord};
pub use dispatcher::EventDispatcher;
pub use events::{AppEvent, ErrorEvent, NavigateEvent, StateChangeEvent};
pub use handler::{CustomHandlerId, HandlerOptions};
pub use response::EventResponse;
pub use result::DispatchResult;
pub use types::{CustomEvent, DispatchPhase, EventEnvelope, EventId, EventMeta, EventPriority};

#[cfg(test)]
mod tests {
    // Empty: the tests are in the submodules
}
