//! SearchBar widget with Query DSL support
//!
//! A search input widget that parses queries in real-time and provides
//! visual feedback for query syntax.

mod edit;
mod view;

use crate::query::{ParseError, Query};
use crate::style::Color;
use crate::utils::EditState;
use crate::widget::traits::WidgetProps;
use crate::{impl_props_builders, impl_styled_view};

/// A search bar widget with query DSL parsing
///
/// # Example
///
/// ```rust
/// use revue::query::{QueryValue, Queryable};
/// use revue::widget::{search_bar, SearchBar};
///
/// struct Post {
///     author: &'static str,
///     title: &'static str,
/// }
///
/// impl Queryable for Post {
///     fn field_value(&self, field: &str) -> Option<QueryValue> {
///         match field {
///             "author" => Some(QueryValue::String(self.author.into())),
///             _ => None,
///         }
///     }
///     fn full_text(&self) -> String {
///         self.title.into()
///     }
/// }
///
/// let items = [
///     Post { author: "john", title: "Hello" },
///     Post { author: "jane", title: "World" },
/// ];
///
/// let mut search = search_bar()
///     .placeholder("Search (e.g., author:john status:active)")
///     .width(50);
///
/// // Handle input
/// search.input('a');
/// search.set_query("author:john");
///
/// // Get parsed query
/// if let Some(query) = search.query() {
///     let filtered = query.filter_items(&items);
///     assert_eq!(filtered.len(), 1);
///     assert_eq!(filtered[0].title, "Hello");
/// }
/// ```
#[derive(Clone)]
pub struct SearchBar {
    /// The query text and its cursor, edited as every single-line field is
    /// (#985)
    state: EditState,
    /// Horizontal scroll of the query, in columns, kept between renders so
    /// the view moves only as far as the cursor needs
    scroll_x: std::cell::Cell<usize>,
    /// Parsed query (if valid)
    parsed_query: Option<Query>,
    /// Parse error (if invalid)
    parse_error: Option<ParseError>,
    /// Placeholder text
    placeholder: String,
    /// Width
    width: u16,
    /// Whether input is focused
    focused: bool,
    /// Whether to show query hints
    show_hints: bool,
    /// Search icon
    icon: char,
    /// Colors (`bg_color: None` takes the stylesheet's, else [`BAR_BG`])
    bg_color: Option<Color>,
    border_color: Color,
    /// The color the builder named, if it named one - see #656.
    text_color: Option<Color>,
    placeholder_color: Color,
    error_color: Color,
    /// Widget properties
    props: WidgetProps,
}

/// The field's background when neither the builder nor the stylesheet sets one
const BAR_BG: Color = Color::rgb(30, 30, 40);

impl SearchBar {
    /// The field's background: the builder's, else the stylesheet's, else
    /// [`BAR_BG`]
    fn field_bg(&self, ctx: &crate::widget::traits::RenderContext) -> Color {
        self.bg_color.unwrap_or_else(|| ctx.css_background(BAR_BG))
    }

    /// Create a new search bar
    pub fn new() -> Self {
        Self {
            state: EditState::single_line(),
            scroll_x: std::cell::Cell::new(0),
            parsed_query: Some(Query::new()),
            parse_error: None,
            placeholder: "Search...".to_string(),
            width: 40,
            focused: false,
            show_hints: true,
            icon: '🔍',
            bg_color: None,
            border_color: Color::rgb(80, 80, 100),
            text_color: None,
            placeholder_color: Color::rgb(100, 100, 120),
            error_color: Color::RED,
            props: WidgetProps::new(),
        }
    }

    /// Set placeholder text
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Set width
    pub fn width(mut self, width: u16) -> Self {
        self.width = width.max(10);
        self
    }

    /// Set search icon
    pub fn icon(mut self, icon: char) -> Self {
        self.icon = icon;
        self
    }

    /// Show/hide query hints
    pub fn show_hints(mut self, show: bool) -> Self {
        self.show_hints = show;
        self
    }

    /// Set colors
    pub fn colors(mut self, bg: Color, border: Color, text: Color) -> Self {
        self.bg_color = Some(bg);
        self.border_color = border;
        self.text_color = Some(text);
        self
    }

    /// Set error color
    pub fn error_color(mut self, color: Color) -> Self {
        self.error_color = color;
        self
    }

    /// Focus the search bar
    pub fn focus(&mut self) {
        self.focused = true;
    }

    /// Unfocus the search bar
    pub fn blur(&mut self) {
        self.focused = false;
    }

    /// Check if focused
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Get current input text
    pub fn get_input(&self) -> &str {
        self.state.line(0).unwrap_or("")
    }

    /// Set the query (the cursor goes to its end) and parse it
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.state.set_text(query.into());
        let end = self.state.end();
        self.state.set_cursor(end);
        self.parse_input();
    }

    /// Clear input
    pub fn clear(&mut self) {
        self.state.set_text("");
        self.parsed_query = Some(Query::new());
        self.parse_error = None;
    }

    /// Get parsed query (if valid)
    pub fn query(&self) -> Option<&Query> {
        self.parsed_query.as_ref()
    }

    /// Get parse error (if any)
    pub fn error(&self) -> Option<&ParseError> {
        self.parse_error.as_ref()
    }

    /// Check if query is valid
    pub fn is_valid(&self) -> bool {
        self.parse_error.is_none()
    }
}

impl Default for SearchBar {
    fn default() -> Self {
        Self::new()
    }
}

impl_styled_view!(SearchBar);
impl_props_builders!(SearchBar);

/// Helper function to create a search bar
pub fn search_bar() -> SearchBar {
    SearchBar::new()
}
