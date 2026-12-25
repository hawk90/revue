//! Unicode and text handling
//!
//! This module provides utilities for working with text in a terminal context,
//! including bidirectional text support, character width calculation, and text wrapping.
//!
//! # Features
//!
//! | Feature | Description | Use Case |
//!|---------|-------------|----------|
//! | **Bidirectional Text** | RTL/LTR text detection and rendering | Arabic, Hebrew |
//! | **Character Width** | Display width calculation | Layout, alignment |
//! | **Text Wrapping** | Word/character wrapping with overflow | Truncation, wrapping |
//! | **Grapheme Clusters** | Reversing text cluster by cluster | Emoji, combining marks |
//!
//! # Quick Start
//!
//! ## Character Width
//!
//! ```rust
//! use revue::text::char_width;
//!
//! // ASCII characters are width 1
//! assert_eq!(char_width('A'), 1);
//!
//! // Wide characters (CJK, emoji) are width 2
//! assert_eq!(char_width('中'), 2);
//! assert_eq!(char_width('🎨'), 2);
//!
//! // Combining characters are width 0
//! assert_eq!(char_width('\u{0300}'), 0);
//! ```
//!
//! ## Text Wrapping
//!
//! Every wrapped text in revue breaks by the same rules (#1474): at
//! spaces, after hyphens, and between CJK characters or emoji, with a word
//! wider than the width broken across rows. The whitespace at a break is
//! dropped; spaces inside a row are kept. Each `\n` starts a row, so empty
//! text is one empty row, and a width of 0 is taken as 1: nothing is lost.
//!
//! ```rust
//! use revue::text::{truncate, wrap_chars, wrap_words};
//!
//! assert_eq!(wrap_words("The quick brown fox", 10), ["The quick", "brown fox"]);
//! assert_eq!(wrap_words("Hello world!", 5), ["Hello", "world", "!"]);
//! assert_eq!(wrap_words("well-known", 6), ["well-", "known"]);
//! assert_eq!(wrap_words("가나다", 4), ["가나", "다"]);
//! assert_eq!(wrap_words("", 10), [""]);
//!
//! // Breaking anywhere, keeping every character
//! assert_eq!(wrap_chars("let x = 1;", 4), ["let ", "x = ", "1;"]);
//!
//! // Truncate with ellipsis
//! assert_eq!(truncate("Long text here", 10), "Long text…");
//! ```
//!
//! ## Bidirectional Text
//!
//! ```rust
//! use revue::text::{contains_rtl, detect_direction, mirror_char, ResolvedDirection};
//!
//! // Detect text direction
//! assert_eq!(detect_direction("Hello"), ResolvedDirection::Ltr);
//! assert_eq!(detect_direction("مرحبا"), ResolvedDirection::Rtl);
//!
//! // Check for RTL
//! assert!(contains_rtl("Hello مرحبا World"));
//!
//! // Mirror characters for RTL display
//! assert_eq!(mirror_char('('), ')');
//! assert_eq!(mirror_char('<'), '>');
//! ```
//!
//! # Bidi (Bidirectional Text)
//!
//! Reorders mixed LTR/RTL text for display. Widgets do not do this themselves:
//!
//! ```rust
//! use revue::text::{BidiInfo, TextDirection};
//!
//! let bidi = BidiInfo::new("abc שלום def", TextDirection::Auto);
//!
//! // Runs in visual (left-to-right) order for rendering
//! for &i in &bidi.visual_order {
//!     let run = &bidi.runs[i];
//!     println!("{:?} {:?}: {}", run.direction, run.range, run.text);
//! }
//!
//! // Or the whole line, reordered
//! assert_eq!(bidi.visual_text(), "abc םולש def");
//! ```
//!
//! # Text Overflow
//!
//! Handle text that exceeds available space:
//!
//! ```rust
//! use revue::text::{truncate, truncate_middle, Overflow, TextWrapper, WrapMode};
//!
//! // Truncate at end
//! assert_eq!(truncate("Very long text", 10), "Very long…");
//!
//! // Truncate in middle
//! assert_eq!(truncate_middle("Very long text here", 10), "Very… here");
//!
//! // Truncate without indicator
//! let clip = TextWrapper::new(10).mode(WrapMode::NoWrap).overflow(Overflow::Clip);
//! assert_eq!(clip.wrap("Very long text"), ["Very long "]);
//! ```
//!
//! # Character Width Tables
//!
//! Uses Unicode standard width assignments:
//!
//! | Category | Width | Examples |
//!|----------|-------|----------|
//! | ASCII | 1 | A-Z, a-z, 0-9, punctuation |
//! | Wide (East Asian) | 2 | CJK, Hangul, fullwidth |
//! | Ambiguous | 1 | Greek, Cyrillic (some) |
//! | Combining | 0 | Accents, diacritics |
//! | Zero-width | 0 | Zero-width joiner, non-joiner |
//!
//! # Text Alignment
//!
//! ```rust
//! use revue::text::{ResolvedDirection, RtlLayout, TextAlign};
//!
//! let text = "Hello";
//! let width = 10;
//! let layout = |align| RtlLayout::new(width, ResolvedDirection::Ltr).align(align);
//!
//! // Left align
//! let aligned = layout(TextAlign::Left).pad(text, text.len());
//! assert_eq!(aligned, "Hello     ");
//!
//! // Center align
//! let aligned = layout(TextAlign::Center).pad(text, text.len());
//! assert_eq!(aligned, "  Hello   ");
//!
//! // Right align
//! let aligned = layout(TextAlign::Right).pad(text, text.len());
//! assert_eq!(aligned, "     Hello");
//! ```

pub mod bidi;
mod width;
mod wrap;

#[allow(deprecated)] // never read (#799)
pub use bidi::BidiConfig;
pub use bidi::{
    contains_rtl, detect_direction, is_rtl_char, mirror_char, reverse_graphemes, BidiClass,
    BidiInfo, BidiRun, ResolvedDirection, RtlLayout, TextAlign, TextDirection,
};
pub use width::char_width;
#[allow(deprecated)] // never read (#1759)
pub use width::CharWidthTable;
// Markdown breaks its styled lines by the same rows (#1474)
#[cfg(feature = "markdown")]
pub(crate) use wrap::{char_rows, word_rows};
pub use wrap::{
    truncate, truncate_middle, wrap_chars, wrap_text, wrap_words, Overflow, TextWrapper, WrapMode,
};
