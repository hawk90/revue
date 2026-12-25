//! Syntax highlighting for code blocks
//!
//! Provides simple keyword-based syntax highlighting for common programming languages.

mod highlighter;
mod language;
mod theme;
mod types;

pub use helpers::{highlight, highlight_line};

mod helpers;

pub use highlighter::SyntaxHighlighter;
pub use language::Language;
pub use theme::SyntaxTheme;
pub use types::{Token, TokenType};

#[cfg(test)]
mod tests;
