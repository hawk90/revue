//! Syntax highlighting themes

use super::types::TokenType;
use crate::style::themes::{dracula, monokai, nord};
use crate::style::Color;

/// Theme for syntax highlighting
#[derive(Debug, Clone)]
pub struct SyntaxTheme {
    /// Color for keywords (fn, let, if, etc.)
    pub keyword: Color,
    /// Color for types (int, String, etc.)
    pub type_: Color,
    /// Color for string literals
    pub string: Color,
    /// Color for number literals
    pub number: Color,
    /// Color for comments
    pub comment: Color,
    /// Color for function names
    pub function: Color,
    /// Color for operators and punctuation
    pub operator: Color,
    /// Color for macros (Rust)
    pub macro_: Color,
    /// Color for attributes/decorators
    pub attribute: Color,
    /// Color for normal text
    pub normal: Color,
}

impl Default for SyntaxTheme {
    fn default() -> Self {
        Self::monokai()
    }
}

impl SyntaxTheme {
    /// Monokai-inspired theme
    pub fn monokai() -> Self {
        Self {
            keyword: monokai::PINK,
            type_: monokai::CYAN,
            string: monokai::YELLOW,
            number: monokai::PURPLE,
            comment: monokai::FG_SECONDARY,
            function: monokai::ACCENT,
            operator: monokai::PINK,
            macro_: monokai::CYAN,
            attribute: monokai::PURPLE,
            normal: monokai::FG_PRIMARY,
        }
    }

    /// Nord-inspired theme
    pub fn nord() -> Self {
        Self {
            keyword: nord::FROST_2,
            type_: nord::FROST_0,
            string: nord::AURORA_GREEN,
            number: nord::AURORA_PURPLE,
            comment: nord::TEXT_MUTED,
            function: nord::FROST_1,
            operator: nord::FROST_2,
            macro_: nord::AURORA_ORANGE,
            attribute: nord::AURORA_PURPLE,
            normal: nord::SNOW_STORM_0,
        }
    }

    /// Dracula-inspired theme
    pub fn dracula() -> Self {
        Self {
            keyword: dracula::PINK,
            type_: dracula::CYAN,
            string: dracula::YELLOW,
            number: dracula::ACCENT,
            comment: dracula::FG_SECONDARY,
            function: dracula::SUCCESS,
            operator: dracula::PINK,
            macro_: dracula::WARNING,
            attribute: dracula::ACCENT,
            normal: dracula::FG_PRIMARY,
        }
    }

    /// One Dark-inspired theme
    pub fn one_dark() -> Self {
        Self {
            keyword: Color::rgb(198, 120, 221),   // Purple
            type_: Color::rgb(229, 192, 123),     // Yellow
            string: Color::rgb(152, 195, 121),    // Green
            number: Color::rgb(209, 154, 102),    // Orange
            comment: Color::rgb(92, 99, 112),     // Gray
            function: Color::rgb(97, 175, 239),   // Blue
            operator: Color::rgb(171, 178, 191),  // Light gray
            macro_: Color::rgb(86, 182, 194),     // Cyan
            attribute: Color::rgb(209, 154, 102), // Orange
            normal: Color::rgb(171, 178, 191),    // Light gray
        }
    }

    /// Get color for token type
    pub fn color(&self, token_type: TokenType) -> Color {
        match token_type {
            TokenType::Normal => self.normal,
            TokenType::Keyword => self.keyword,
            TokenType::Type => self.type_,
            TokenType::String => self.string,
            TokenType::Number => self.number,
            TokenType::Comment => self.comment,
            TokenType::Function => self.function,
            TokenType::Operator => self.operator,
            TokenType::Macro => self.macro_,
            TokenType::Attribute => self.attribute,
        }
    }
}
