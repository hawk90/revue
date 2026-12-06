//! Terminal rendering system for TUI applications
//!
//! Double buffering and efficient diff-based updates for optimal performance.
//!
//! # Architecture
//!
//! The rendering system is composed of:
//!
//! | Component | Description | Module |
//! |-----------|-------------|--------|
//! | **Backend** | Low-level terminal I/O abstraction | [`backend`] |
//! | **Buffer** | Double-buffered screen state | (see [`Buffer`]) |
//! | **Cell** | Individual terminal cell (char, colors, modifiers) | (see [`Cell`]) |
//! | **Terminal** | High-level diff-based renderer | (see [`Terminal`]) |
//! | **Diff** | Efficient buffer diffing algorithm | (see [`diff`](diff())) |
//! | **Images** | Kitty, iTerm2, and Sixel graphics | Available with `image` feature |
//!
//! # Quick Start
//!
//! ```rust
//! use revue::render::{Buffer, Terminal};
//!
//! // Create terminal (`Terminal::new(std::io::stdout())` for the real one;
//! // any writer works, here an in-memory one)
//! let mut terminal = Terminal::with_size(Vec::new(), 20, 2);
//!
//! // Create buffer matching terminal size
//! let (width, height) = terminal.size();
//! let mut buffer = Buffer::new(width, height);
//!
//! // Draw to buffer
//! buffer.put_str(0, 0, "Hello, World!");
//!
//! // Render with diffing
//! terminal.render(&buffer)?;
//! let output = String::from_utf8_lossy(terminal.writer());
//! assert!(output.contains("Hello,") && output.contains("World!")); // the space is skipped
//! # Ok::<(), revue::Error>(())
//! ```
//!
//! # Double Buffering
//!
//! Revue uses double buffering for efficient rendering:
//!
//! 1. Two buffers of the same size are allocated
//! 2. Each frame renders to the "back" buffer
//! 3. Buffers are compared to find minimal changes
//! 4. Only changed cells are written to the terminal
//! 5. Buffers are swapped for the next frame
//!
//! # Cell Rendering
//!
//! ```rust
//! use revue::render::{Cell, Modifier};
//! use revue::style::Color;
//!
//! // Create a styled cell
//! let cell = Cell::new('A')
//!     .fg(Color::BLUE)
//!     .bg(Color::BLACK)
//!     .bold();
//! assert_eq!(cell.modifier, Modifier::BOLD);
//! assert_eq!(cell.fg, Some(Color::BLUE));
//! ```
//!
//! # Image Support
//!
//! ```rust
//! # #[cfg(feature = "image")]
//! # {
//! use revue::render::{ImageEncoder, ImageProtocol};
//!
//! // Detect image support
//! let protocol = ImageProtocol::detect();
//! if protocol.is_supported() {
//!     // Encode an image as that protocol's escape sequence
//!     let red_pixel = ImageEncoder::from_rgb(vec![255, 0, 0], 1, 1).protocol(protocol);
//!     let _escape = red_pixel.encode(2, 1, 1);
//! }
//!
//! let kitty = ImageEncoder::from_rgb(vec![255, 0, 0], 1, 1).protocol(ImageProtocol::Kitty);
//! assert!(kitty.encode(2, 1, 1).starts_with("\x1b_G"));
//! # }
//! ```
//!
//! # Performance
//!
//! - Diff-based updates minimize terminal writes
//! - Batch operations group multiple cell updates
//! - ANSI escape sequences are cached
//! - Terminal capabilities are detected once

pub mod backend;
mod batch;
mod buffer;
mod cell;
mod diff;
#[cfg(feature = "image")]
pub mod image_protocol;
mod terminal;

pub use backend::{Backend, BackendCapabilities, CrosstermBackend};
pub use batch::{BatchStats, RenderBatch, RenderOp};
pub use buffer::{Buffer, BufferError};
pub use cell::{Cell, Modifier};
pub use diff::{diff, Change};
#[cfg(feature = "image")]
pub use image_protocol::{
    GraphicsCapabilities, ImageEncoder, ImageProtocol, Iterm2Image, KittyImage, PixelFormat,
    SixelEncoder,
};
pub(crate) use terminal::catch_panic;
pub use terminal::{install_panic_hook, restore_terminal, stdout_terminal, Terminal};
