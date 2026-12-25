//! Developer widgets - Development and debugging tools
//!
//! This module provides widgets specifically designed for developer tools,
//! debugging, and terminal-based development environments.
//!
//! # Widget Categories
//!
//! ## Editor & Terminal
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`CodeEditor`] | Code editor with syntax highlighting | [`code_editor()`] |
//! | [`Terminal`] | Shows terminal output the app writes to it (starts no shell) | [`terminal()`] |
//!
//! ## HTTP & API
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`HttpClient`] | HTTP request widget | [`http_client()`] |
//! | `http_get`, `http_post`, etc. | HTTP method shortcuts | See crate::http_get |
//!
//! ## AI & Streaming
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`AiStream`] | AI streaming text widget | [`ai_stream()`] |
//!
//! ## Presentations
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`Presentation`] | Slideshow/presentation mode | [`presentation()`] |
//!
//! ## Monitoring
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | `ProcessMonitor` | System process monitor | `htop()`, `process_monitor()` |
//!
//! *Requires `sysinfo` feature*
//!
//! ## Text Processing
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | `DiffViewer` | Diff/patch viewer | `diff_viewer()` |
//! | `TreeSitterHighlighter` | Syntax highlighting | - |
//!
//! *Requires `diff` feature for DiffViewer, `syntax-highlighting` for TreeSitterHighlighter*
//!
//! ## Editor Modes
//!
//! | Widget | Description | Constructor |
//! |--------|-------------|-------------|
//! | [`VimState`] | Vim mode for text input | [`vim_state()`] |
//!
//! # Quick Start
//!
//! ## Code Editor
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{code_editor, Language};
//!
//! let editor = code_editor()
//!     .language(Language::Rust)
//!     .content("fn main() { println!(\"Hello\"); }")
//!     .line_numbers(true);
//! assert_eq!(editor.line_count(), 1);
//! assert_eq!(editor.get_content(), "fn main() { println!(\"Hello\"); }");
//! ```
//!
//! ## HTTP Client
//!
//! The widget does not send the request itself: the app takes it, runs it
//! (with an [`HttpBackend`] in a task, for example) and hands back the result.
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{http_client, HttpMethod, HttpResponse, RequestState};
//!
//! let mut client = http_client()
//!     .url("https://api.example.com/data")
//!     .method(HttpMethod::GET);
//!
//! client.send();
//! let pending = client.take_request().unwrap();
//! assert_eq!(pending.request.url(), "https://api.example.com/data");
//!
//! let response = HttpResponse { status: 200, ..Default::default() };
//! client.complete(pending.id, Ok(response));
//! assert_eq!(client.state(), RequestState::Success);
//! assert_eq!(client.response().unwrap().status, 200);
//! ```
//!
//! ## Process Monitor
//!
//! ```rust
//! # #[cfg(feature = "sysinfo")]
//! # {
//! use revue::widget::{htop, ProcessSort};
//!
//! let monitor = htop()
//!     .sort_by(ProcessSort::Cpu)
//!     .update_interval(1000); // ms between refreshes
//! # let _ = monitor;
//! # }
//! ```
//!
//! ## Vim Mode
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::widget::{vim_state, VimMode};
//!
//! let mut vim = vim_state();
//! assert_eq!(vim.mode(), VimMode::Normal);
//! vim.handle_key(&KeyEvent::new(Key::Char('i'))); // Enter insert mode
//! assert_eq!(vim.mode(), VimMode::Insert);
//! ```

pub mod aistream;
pub mod code_editor;
#[cfg(feature = "diff")]
pub mod diff;
pub mod httpclient;
pub mod presentation;
#[cfg(feature = "sysinfo")]
pub mod procmon;
pub mod terminal;
#[cfg(feature = "syntax-highlighting")]
pub mod tree_sitter_highlight;
pub mod vim;

// Re-exports for convenience
pub use aistream::{ai_response, ai_stream, AiStream, StreamCursor, StreamStatus, TypingStyle};
pub use code_editor::{
    code_editor, BracketMatch, BracketPair, CodeEditor, EditorConfig, IndentStyle,
};
#[cfg(feature = "diff")]
pub use diff::{diff, diff_viewer, ChangeType, DiffColors, DiffLine, DiffMode, DiffViewer};
#[cfg(feature = "http")]
pub use httpclient::ReqwestBackend;
pub use httpclient::{
    delete as http_delete, get as http_get, http_client, patch as http_patch, post as http_post,
    put as http_put, ContentType, HttpBackend, HttpClient, HttpColors, HttpMethod, HttpRequest,
    HttpResponse, MockHttpBackend, PendingRequest, RequestBuilder, RequestId, RequestState,
    ResponseView,
};
pub use presentation::{presentation, slide, Presentation, Slide, SlideAlign, Transition};
#[cfg(feature = "sysinfo")]
pub use procmon::{
    htop, process_monitor, ProcColors, ProcessInfo, ProcessMonitor, ProcessSort, ProcessView,
};
pub use terminal::{terminal, CursorStyle, TermCell, TermLine, Terminal, TerminalAction};
#[cfg(feature = "syntax-highlighting")]
pub use tree_sitter_highlight::TreeSitterHighlighter;
pub use vim::{vim_state, VimAction, VimCommandResult, VimMode, VimMotion, VimState};
