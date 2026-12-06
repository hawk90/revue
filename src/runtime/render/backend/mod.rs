//! Terminal backend abstraction
//!
//! This module provides a trait-based abstraction for terminal backends,
//! allowing the framework to support multiple terminal libraries.
//!
//! # Available Backends
//!
//! - `CrosstermBackend` - Cross-platform backend using crossterm
//!
//! # Example
//!
//! ```rust
//! use revue::render::{Backend, CrosstermBackend, Terminal};
//!
//! let backend = CrosstermBackend::new(Vec::new()); // `std::io::stdout()` for the real one
//! let mut terminal = Terminal::with_size(backend, 80, 24);
//! terminal.hide_cursor()?;
//! assert!(!terminal.writer().writer().is_empty());
//! # Ok::<(), revue::Error>(())
//! ```

mod crossterm;
mod traits;

pub use self::crossterm::CrosstermBackend;
pub use traits::{Backend, BackendCapabilities};
