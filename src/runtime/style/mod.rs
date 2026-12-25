//! CSS styling system for Revue.
//!
//! Variables, selectors, theming, and parsing of transitions and animations:
//! a subset of CSS3 for terminal UIs.
//!
//! # Supported CSS Features
//!
//! | Feature | Example | Notes |
//! |---------|---------|-------|
//! | Variables | `--primary: #bd93f9` | Defined in `:root` only |
//! | Selectors | `.class`, `#id`, `:hover` | See [`crate::dom`] for the full list |
//! | Transitions | `opacity 0.3s ease` | A `transition` declaration starts nothing by itself |
//! | Animations | `@keyframes fade { ... }` | [`StyleSheet::animation`] builds one to run yourself |
//! | Colors | `#hex`, `rgb()`, `hsl()`, named | |
//! | Units | `10`, `10px`, `50%` | `px` is one cell; no `em`/`rem` |
//!
//! # Quick Start
//!
//! ```rust
//! use revue::style::{parse_css, Color};
//!
//! let css = r#"
//!     :root {
//!         --primary: #bd93f9;
//!         --bg: #282a36;
//!     }
//!
//!     .button {
//!         background: var(--primary);
//!         color: var(--bg);
//!     }
//!
//!     .button:hover {
//!         background: #ff79c6;
//!     }
//! "#;
//!
//! let stylesheet = parse_css(css)?;
//! assert_eq!(stylesheet.rules.len(), 2); // `:root` holds the variables
//! assert_eq!(stylesheet.variables.get("--primary").map(String::as_str), Some("#bd93f9"));
//! # let _ = Color::RED;
//! # Ok::<(), revue::style::ParseError>(())
//! ```
//!
//! # CSS Variables
//!
//! Define variables in `:root` and use with `var()`:
//!
//! ```css
//! :root {
//!     --primary: #bd93f9;
//!     --success: #50fa7b;
//!     --error: #ff5555;
//! }
//!
//! .success { color: var(--success); }
//! .error { color: var(--error); }
//! .button { background: var(--primary, #888); } /* with fallback */
//! ```
//!
//! # Selectors
//!
//! Supported selectors:
//!
//! | Selector | Example | Description |
//! |----------|---------|-------------|
//! | Type | `button` | Element type |
//! | Class | `.primary` | CSS class |
//! | ID | `#submit` | Unique ID |
//! | Pseudo | `:hover`, `:focus` | State |
//! | Descendant | `.panel .title` | Nested |
//! | Child | `.panel > .title` | Direct child |
//!
//! # Transitions
//!
//! Declare which property changes to animate. The declaration starts nothing by
//! itself: a widget or the app starts the transition (see [`TransitionManager`]).
//!
//! ```css
//! .button {
//!     background: #444;
//!     transition: background 0.3s ease;
//! }
//!
//! .button:hover {
//!     background: #666;
//! }
//! ```
//!
//! Available easing functions:
//! - `linear` - Constant speed
//! - `ease` - Quick start, slow end
//! - `ease-in` - Slow start
//! - `ease-out` - Slow end
//! - `ease-in-out` - Slow start and end
//! - `cubic-bezier(x1, y1, x2, y2)` - Custom curve
//!
//! # Built-in Themes
//!
//! Pre-built themes in [`themes`] module:
//!
//! | Theme | Description |
//! |-------|-------------|
//! | [`themes::dracula`] | Dark purple theme |
//! | [`themes::nord`] | Arctic blue theme |
//! | [`themes::monokai`] | Classic dark theme |
//! | [`themes::gruvbox`] | Retro groove theme |
//! | [`themes::catppuccin`] | Pastel dark theme |
//!
//! ```rust
//! use revue::style::themes::dracula;
//! # use revue::style::Color;
//!
//! let bg = dracula::BG_PRIMARY;    // #282a36
//! let accent = dracula::ACCENT;     // #bd93f9
//! assert_eq!(bg, Color::hex(0x282a36));
//! assert_eq!(accent, Color::hex(0xbd93f9));
//! ```
//!
//! # Color
//!
//! The [`Color`] type supports:
//!
//! ```rust
//! use revue::style::Color;
//!
//! // Named colors
//! let red = Color::RED;
//! let cyan = Color::CYAN;
//! assert_eq!((red.r, red.g, red.b), (255, 0, 0));
//! assert_eq!(cyan, Color::rgb(0, 255, 255));
//!
//! // RGB
//! let custom = Color::rgb(189, 147, 249);
//!
//! // Hex (in CSS)
//! // #bd93f9
//! assert_eq!(custom, Color::hex(0xbd93f9));
//! ```

mod animation;
mod computed;
pub mod error;
mod parser;
mod properties;
mod theme;
mod theme_signal;
pub mod themes;
mod transition;

pub use animation::{
    easing, widget_animations, Animation, AnimationDirection, AnimationFillMode, AnimationGroup,
    AnimationState, Animations, Choreographer, CssKeyframe, GroupMode, KeyframeAnimation, Stagger,
    Tween,
};
pub use computed::ComputedStyle;
pub use error::{
    suggest_property, ErrorCode, ParseErrors, RichParseError, Severity, SourceLocation, Suggestion,
    KNOWN_PROPERTIES,
};
pub use parser::{
    apply_declaration, Declaration, KeyframeBlock, KeyframesDefinition, Rule, StyleSheet,
};
// A color word as CSS reads it, for markup that names colors
pub(crate) use parser::parse_color;
pub use properties::*;
pub use theme::{
    shared_theme, theme_manager, Palette, SharedTheme, Theme, ThemeBuilder, ThemeChangeListener,
    ThemeColors, ThemeManager, ThemeVariant, Themes,
};
pub use theme_signal::{
    cycle_theme, get_theme, register_theme, set_theme, set_theme_by_id, theme_ids,
    theme_to_css_variables, toggle_theme, use_theme,
};
pub use themes::BuiltinTheme;
pub use transition::{
    effective_duration, lerp_f32, lerp_u8, should_skip_animation, ActiveTransition, Easing,
    Transition, TransitionManager, Transitions,
};

/// Parse a CSS file
pub fn parse_css(css: &str) -> Result<StyleSheet, ParseError> {
    parser::parse(css)
}

/// CSS parsing error with rich context
///
/// Provides detailed error messages with source location, suggestions,
/// and error codes for easy debugging.
///
/// # Example
///
/// ```rust
/// use revue::style::parse_css;
///
/// let css = ".button { color: red; ";
/// match parse_css(css) {
///     Ok(_) => unreachable!("the block is not closed"),
///     Err(e) => {
///         // Get rich error output
///         println!("{}", e.pretty_print(css));
///         assert!(e.pretty_print(css).contains(".button"));
///     }
/// }
/// ```
#[derive(Debug, Clone)]
pub struct ParseError {
    /// Line number where error occurred (1-indexed)
    pub line: usize,
    /// Column number (1-indexed)
    pub column: usize,
    /// Error message
    pub message: String,
    /// Error code for documentation lookup
    pub code: ErrorCode,
    /// Source offset
    pub offset: usize,
    /// Span length
    pub length: usize,
    /// Suggestions for fixing
    pub suggestions: Vec<String>,
}

impl ParseError {
    /// Create a new parse error
    pub fn new(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self {
            line,
            column,
            message: message.into(),
            code: ErrorCode::InvalidSyntax,
            offset: 0,
            length: 1,
            suggestions: Vec::new(),
        }
    }

    /// Create from a byte offset in source
    pub fn at_offset(message: impl Into<String>, source: &str, offset: usize) -> Self {
        let loc = SourceLocation::from_offset(source, offset);
        Self {
            line: loc.line,
            column: loc.column,
            message: message.into(),
            code: ErrorCode::InvalidSyntax,
            offset,
            length: 1,
            suggestions: Vec::new(),
        }
    }

    /// Set error code
    pub fn with_code(mut self, code: ErrorCode) -> Self {
        self.code = code;
        self
    }

    /// Set span length
    pub fn with_length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Add a suggestion
    pub fn suggest(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestions.push(suggestion.into());
        self
    }

    /// Pretty print with source context
    pub fn pretty_print(&self, source: &str) -> String {
        let rich = self.to_rich();
        rich.pretty_print(source)
    }

    /// Convert to RichParseError
    pub fn to_rich(&self) -> RichParseError {
        let mut error = RichParseError::new(
            self.code,
            &self.message,
            SourceLocation::new(self.line, self.column, self.offset, self.length),
        );
        for s in &self.suggestions {
            error.suggestions.push(Suggestion::new(s.clone()));
        }
        error
    }
}

impl std::error::Error for ParseError {}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}] CSS error at line {}, column {}: {}",
            self.code, self.line, self.column, self.message
        )
    }
}
