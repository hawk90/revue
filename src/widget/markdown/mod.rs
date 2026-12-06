//! Markdown widget for rendering markdown content
//!
//! This module provides a comprehensive markdown renderer with syntax highlighting,
//! table of contents generation, and support for CommonMark syntax.
//!
//! ## Features
//!
//! - **Full CommonMark support** via pulldown-cmark
//! - **Syntax highlighting** for fenced code blocks, by the fence language
//! - **Table of contents** generation
//! - **Admonitions** (note, tip, warning, danger)
//! - **Footnotes** support
//! - **Task lists** with checkboxes
//! - **Headings** with FIGLET big text option
//! - **Links** with styling
//! - **Block quotes** with styling
//! - **Code blocks** with line numbers
//! - **Horizontal rules**
//!
//! # Quick Start
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let source = "# Welcome to Revue\n\nThis is **bold** and this is *italic*.\n\n## Features\n\n- CSS styling\n- Reactive state\n- 100+ widgets\n\n> Tip: Check out the docs!";
//!
//! let view = markdown(source).show_toc(true);
//! ```
//!
//! # Width
//!
//! The widget lays its text out at the width it is drawn at. Paragraphs,
//! headings, list items, quotes, footnotes and the table of contents wrap
//! at word boundaries: a list item's further rows line up after its bullet
//! or number, and every row of a quote starts with the quote bar. A code
//! block line too long for the box goes on over the next rows, inside the
//! box. A table wider than its room fits it: the widest columns shrink
//! first, and a cell's text wraps inside its column (a table too narrow for
//! a column per character is cut at the edge). FIGlet headings and rules are
//! drawn as they are and cut at the edge.
//!
//! # Nesting
//!
//! List items and quotes hold other blocks. Every row drawn inside one
//! starts with its prefix, after the prefixes of the items and quotes
//! around it: the bullet, number or task box on an item's first row and
//! blank columns under it after, the quote bar on every row of a quote
//! (in a callout's color for a callout). A paragraph, heading, code block,
//! table or nested list inside an item lines up with the item's text, and
//! the block is laid out at the width less the prefixes.
//!
//! [`Markdown::lines`] is the layout without a width limit;
//! [`Markdown::lines_at`] is the layout at a width, as drawn.
//!
//! # Configuration
//!
//! ```rust
//! use revue::style::Color;
//! use revue::widget::markdown::{Markdown, MarkdownConfig};
//! use revue::widget::PLACEHOLDER_FG;
//!
//! let config = MarkdownConfig {
//!     link_fg: Color::CYAN,
//!     code_fg: Color::YELLOW,
//!     heading_fg: Color::WHITE,
//!     quote_fg: PLACEHOLDER_FG,
//!     show_toc: true,
//!     syntax_highlight: true,
//!     code_line_numbers: true,
//!     ..Default::default()
//! };
//!
//! // A widget's settings are its `config`; the builders set them too
//! let mut doc = Markdown::new("# Title");
//! doc.config = config;
//! let built = Markdown::new("# Title").show_toc(true).code_line_numbers(true);
//! assert_eq!(doc.config.show_toc, built.config.show_toc);
//! assert_eq!(doc.config.code_line_numbers, built.config.code_line_numbers);
//! ```

#![allow(missing_docs)]

mod blocks;
mod events;
mod helpers;
pub mod parser;
pub mod types;
mod wrap;

use crate::render::Cell;
use crate::style::Color;
use crate::utils::figlet::FigletFont;
use crate::utils::syntax::SyntaxTheme;
use crate::widget::theme::PLACEHOLDER_FG;
use crate::widget::traits::{RenderContext, View, WidgetProps};
use crate::{impl_props_builders, impl_styled_view};
use std::borrow::Cow;

pub use types::{AdmonitionType, FootnoteDefinition, Line, StyledText, TocEntry};

// Re-export helpers
pub use helpers::markdown;

/// Markdown configuration options
#[derive(Clone, Debug)]
pub struct MarkdownConfig {
    pub link_fg: Color,
    pub code_fg: Color,
    pub heading_fg: Color,
    pub quote_fg: Color,
    pub toc_fg: Color,
    pub figlet_font: Option<FigletFont>,
    pub figlet_max_level: u8,
    pub show_toc: bool,
    pub toc_title: String,
    pub syntax_highlight: bool,
    pub syntax_theme: SyntaxTheme,
    pub code_line_numbers: bool,
    pub code_border: bool,
}

impl Default for MarkdownConfig {
    fn default() -> Self {
        Self {
            link_fg: Color::CYAN,
            code_fg: Color::YELLOW,
            heading_fg: Color::WHITE,
            quote_fg: PLACEHOLDER_FG,
            toc_fg: Color::CYAN,
            figlet_font: None,
            figlet_max_level: 1,
            show_toc: false,
            toc_title: "Table of Contents".to_string(),
            syntax_highlight: true,
            syntax_theme: SyntaxTheme::monokai(),
            code_line_numbers: false,
            code_border: true,
        }
    }
}

/// A markdown widget for rendering markdown content
///
/// It is drawn laid out at the width of its area: see the [module
/// docs](self#width).
#[derive(Clone)]
pub struct Markdown {
    pub source: String,
    /// The source laid out with no width limit: one line per paragraph,
    /// list item or code line. Drawing uses [`lines_at`](Self::lines_at)
    /// the area's width, which is these lines when they all fit and the
    /// source laid out again at that width when one does not.
    pub lines: Vec<Line>,
    pub toc: Vec<TocEntry>,
    pub config: MarkdownConfig,
    pub props: WidgetProps,
}

impl Markdown {
    /// Create a new markdown widget
    pub fn new(source: impl Into<String>) -> Self {
        let source = source.into();
        let toc = Self::extract_toc(&source);
        let config = MarkdownConfig::default();
        let mut md = Self {
            source,
            lines: Vec::new(),
            toc,
            config,
            props: WidgetProps::new(),
        };
        md.lines = md.parse_with_options();
        md
    }

    /// Extract table of contents from markdown source
    fn extract_toc(source: &str) -> Vec<TocEntry> {
        #[cfg(feature = "markdown")]
        use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_FOOTNOTES);

        let parser = Parser::new_ext(source, options);
        let mut toc = Vec::new();
        let mut in_heading = false;
        let mut heading_level: u8 = 1;
        let mut heading_text = String::new();

        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    in_heading = true;
                    heading_level = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    heading_text.clear();
                }
                Event::End(TagEnd::Heading(_)) => {
                    if in_heading && !heading_text.is_empty() {
                        toc.push(TocEntry {
                            level: heading_level,
                            text: heading_text.clone(),
                        });
                    }
                    in_heading = false;
                }
                Event::Text(text) | Event::Code(text) if in_heading => {
                    heading_text.push_str(text.as_ref());
                }
                _ => {}
            }
        }

        toc
    }

    /// Get the table of contents
    pub fn toc(&self) -> &[TocEntry] {
        &self.toc
    }
    // Builder methods for configuration
    pub fn show_toc(mut self, show: bool) -> Self {
        self.config.show_toc = show;
        self.lines = self.parse_with_options();
        self
    }

    pub fn toc_title(mut self, title: impl Into<String>) -> Self {
        self.config.toc_title = title.into();
        self.lines = self.parse_with_options();
        self
    }

    pub fn toc_fg(mut self, color: Color) -> Self {
        self.config.toc_fg = color;
        self.lines = self.parse_with_options();
        self
    }

    pub fn figlet_headings(mut self, enable: bool) -> Self {
        self.config.figlet_font = if enable {
            Some(FigletFont::Block)
        } else {
            None
        };
        self.lines = self.parse_with_options();
        self
    }

    pub fn link_fg(mut self, color: Color) -> Self {
        self.config.link_fg = color;
        self.lines = self.parse_with_options();
        self
    }

    pub fn code_fg(mut self, color: Color) -> Self {
        self.config.code_fg = color;
        self.lines = self.parse_with_options();
        self
    }

    pub fn heading_fg(mut self, color: Color) -> Self {
        self.config.heading_fg = color;
        self.lines = self.parse_with_options();
        self
    }

    pub fn syntax_highlight(mut self, enable: bool) -> Self {
        self.config.syntax_highlight = enable;
        self.lines = self.parse_with_options();
        self
    }

    pub fn syntax_theme(mut self, theme: SyntaxTheme) -> Self {
        self.config.syntax_theme = theme;
        self.lines = self.parse_with_options();
        self
    }

    pub fn code_line_numbers(mut self, enable: bool) -> Self {
        self.config.code_line_numbers = enable;
        self.lines = self.parse_with_options();
        self
    }

    pub fn code_border(mut self, enable: bool) -> Self {
        self.config.code_border = enable;
        self.lines = self.parse_with_options();
        self
    }

    /// Get source markdown
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The number of [`lines`](Self::lines): the rows the source takes with
    /// no width limit. For the rows it takes when drawn, see
    /// [`line_count_at`](Self::line_count_at).
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// The source laid out at `width` columns: the rows the widget draws in
    /// an area that wide, wrapped as the [module docs](self#width) say.
    ///
    /// ```rust
    /// use revue::prelude::*;
    ///
    /// let md = markdown("- one two three");
    /// let rows: Vec<String> = md
    ///     .lines_at(9)
    ///     .iter()
    ///     .map(|line| line.segments.iter().map(|s| s.text.as_str()).collect())
    ///     .collect();
    /// assert_eq!(rows, ["• one two", "  three"]);
    /// ```
    pub fn lines_at(&self, width: u16) -> Cow<'_, [Line]> {
        let width = usize::from(width);
        let fits = self.lines.iter().all(|line| line_width(line) <= width);
        if fits {
            Cow::Borrowed(&self.lines)
        } else {
            Cow::Owned(self.parse_to_width(Some(width)))
        }
    }

    /// The number of rows the widget draws at `width` columns: the length
    /// of [`lines_at`](Self::lines_at).
    pub fn line_count_at(&self, width: u16) -> usize {
        self.lines_at(width).len()
    }
}

impl Default for Markdown {
    fn default() -> Self {
        Self::new("")
    }
}

impl View for Markdown {
    crate::impl_view_meta!("Markdown");

    fn render(&self, ctx: &mut RenderContext) {
        let area = ctx.area;
        if area.width < 1 || area.height < 1 {
            return;
        }
        draw_lines(&self.lines_at(area.width), ctx);
    }
}

/// Columns `line` takes
fn line_width(line: &Line) -> usize {
    line.segments
        .iter()
        .map(|s| crate::utils::display_width(&s.text))
        .sum()
}

/// Draw `lines` from the top of the area, one per row, each cut at the
/// area's right edge.
pub(crate) fn draw_lines(lines: &[Line], ctx: &mut RenderContext) {
    let area = ctx.area;
    for (y, line) in lines.iter().enumerate() {
        if y as u16 >= area.height {
            break;
        }

        let mut x: u16 = 0;
        for segment in &line.segments {
            for ch in segment.text.chars() {
                let cw = crate::utils::char_width(ch) as u16;
                if x + cw > area.width {
                    break;
                }
                let mut cell = Cell::new(ch);
                cell.fg = segment.fg;
                cell.bg = segment.bg;
                cell.modifier = segment.modifier;
                ctx.set(x, y as u16, cell);
                x += cw;
            }
        }
    }
}

impl_styled_view!(Markdown);
impl_props_builders!(Markdown);

// KEEP HERE - Private implementation tests (AdmonitionType internals: from_marker, icon, label, color)
#[cfg(test)]
mod tests {
    //! Markdown widget private implementation tests

    use super::*;
    use crate::style::Color;

    #[test]
    fn test_admonition_type_from_marker() {
        assert_eq!(
            AdmonitionType::from_marker("[!NOTE]"),
            Some(AdmonitionType::Note)
        );
        assert_eq!(
            AdmonitionType::from_marker("[!TIP]"),
            Some(AdmonitionType::Tip)
        );
        assert_eq!(
            AdmonitionType::from_marker("[!IMPORTANT]"),
            Some(AdmonitionType::Important)
        );
        assert_eq!(
            AdmonitionType::from_marker("[!WARNING]"),
            Some(AdmonitionType::Warning)
        );
        assert_eq!(
            AdmonitionType::from_marker("[!CAUTION]"),
            Some(AdmonitionType::Caution)
        );
        assert_eq!(
            AdmonitionType::from_marker("[!note]"),
            Some(AdmonitionType::Note)
        );
        assert_eq!(AdmonitionType::from_marker("NOTE"), None);
        assert_eq!(AdmonitionType::from_marker("[NOTE]"), None);
        assert_eq!(AdmonitionType::from_marker("[!UNKNOWN]"), None);
    }

    #[test]
    fn test_admonition_icon() {
        assert_eq!(AdmonitionType::Note.icon(), "ℹ️ ");
        assert_eq!(AdmonitionType::Tip.icon(), "💡");
        assert_eq!(AdmonitionType::Important.icon(), "❗");
        assert_eq!(AdmonitionType::Warning.icon(), "⚠️ ");
        assert_eq!(AdmonitionType::Caution.icon(), "🔴");
    }

    #[test]
    fn test_admonition_label() {
        assert_eq!(AdmonitionType::Note.label(), "Note");
        assert_eq!(AdmonitionType::Tip.label(), "Tip");
        assert_eq!(AdmonitionType::Important.label(), "Important");
        assert_eq!(AdmonitionType::Warning.label(), "Warning");
        assert_eq!(AdmonitionType::Caution.label(), "Caution");
    }

    #[test]
    fn test_admonition_color() {
        assert_ne!(AdmonitionType::Note.color(), Color::BLACK);
        assert_ne!(AdmonitionType::Tip.color(), Color::BLACK);
        assert_ne!(AdmonitionType::Important.color(), Color::BLACK);
        assert_ne!(AdmonitionType::Warning.color(), Color::BLACK);
        assert_ne!(AdmonitionType::Caution.color(), Color::BLACK);
    }

    #[test]
    fn test_markdown_helper() {
        let md = markdown("Test content");
        assert_eq!(md.source(), "Test content");
    }
}
