//! TextArea widget for multi-line text editing
//!
//! A full-featured text editor widget with:
//! - Multi-line editing
//! - Cursor navigation
//! - Text selection
//! - Undo/redo history
//! - Line numbers
//! - Word wrap
//! - Scrolling
//! - Multi-cursor support
//! - Find/replace functionality

mod content;
#[allow(deprecated)] // Cursor and CursorSet, deprecated in 3.12
mod cursor;
mod editing;
mod find_impl;
mod find_replace;
mod input;
mod layout;
mod multi_cursor;
mod navigation;
mod selection;
mod undo;
mod view;

// Cursor and CursorSet are deprecated (3.12), re-exported until 4.0
#[allow(deprecated)]
pub use cursor::{Cursor, CursorPos, CursorSet};
pub use find_replace::{FindMatch, FindOptions, FindReplaceMode, FindReplaceState};
pub use selection::Selection;

use crate::style::Color;
use crate::utils::EditState;
use crate::widget::syntax::{Language, SyntaxHighlighter, SyntaxTheme};
use crate::widget::traits::WidgetProps;
use crate::{impl_props_builders, impl_styled_view};

/// A multi-line text editor widget
///
/// # Example
///
/// ```rust
/// use revue::prelude::*;
///
/// let mut editor = TextArea::new()
///     .content("Hello, World!\nLine 2")
///     .line_numbers(true)
///     .wrap(true)
///     .focused(true); // only a focused TextArea takes keys
/// assert_eq!(editor.line_count(), 2);
///
/// // Handle key events: typing goes in at the cursor
/// editor.handle_key(&Key::End);
/// editor.handle_key(&Key::Char('a'));
/// assert_eq!(editor.get_content(), "Hello, World!a\nLine 2");
/// ```
///
/// # Keyboard Shortcuts
///
/// The text, cursors, selections and undo are an
/// [`EditState`]: the standard editing keys every
/// text field shares, applied at every cursor. Columns in this API are
/// chars; a cursor is never placed inside a character the user sees as one.
///
/// | Key | Action |
/// |-----|--------|
/// | `Char` | Type it at every cursor, replacing the selection |
/// | `Enter` | New line (not past `max_lines`) |
/// | `Tab` | Type `tab_width` spaces |
/// | `Backspace` / `Delete` | Delete before / after the cursor, or the selection; with Ctrl, a word |
/// | `Left` / `Right` | Move a character; with Ctrl, a word |
/// | `Up` / `Down` | Move a line, keeping the screen column |
/// | `Home` / `End` | Line start / end; with Ctrl, the text's |
/// | `PageUp` / `PageDown` | Scroll the view a page, moving the cursor with it (to the first or last line at the ends) |
/// | Shift + a move | Select |
/// | `Ctrl+A` | Select all |
/// | `Ctrl+Z` / `Ctrl+Y`, `Ctrl+Shift+Z` | Undo / redo |
/// | `Ctrl+Shift+K` | Delete the lines the cursors touch |
///
/// See [`handle_key_event`](Self::handle_key_event) for find, replace and
/// multi-cursor keys. A page is the height of the view at the last render
/// (10 rows before the first render). With wrapping on, pages are counted in
/// screen rows.
#[derive(Clone)]
pub struct TextArea {
    /// The text, its cursors with their selections, and undo (#1261)
    edit: EditState,
    /// Set by [`start_selection`](Self::start_selection): the move methods
    /// extend the selection even before it holds any text
    selecting: bool,
    /// First visible line, kept between renders so the view only moves
    /// when the cursor would leave it
    scroll: std::cell::Cell<usize>,
    /// The first visible row within that line: a wrapped line taller than
    /// the view can start partway down (#1008)
    scroll_row: std::cell::Cell<usize>,
    /// Horizontal scroll in terminal COLUMNS when not wrapping, kept between
    /// renders so the view only moves when the cursor would leave it
    scroll_x: std::cell::Cell<usize>,
    /// Show line numbers
    show_line_numbers: bool,
    /// Enable word wrap
    wrap: bool,
    /// Focused state
    focused: bool,
    /// Tab width
    tab_width: usize,
    /// Placeholder text
    placeholder: Option<String>,
    /// Minimum height in rows (0 = no constraint). Defaults to 3.
    min_height: u16,
    /// Text color
    fg: Option<Color>,
    /// Background color
    bg: Option<Color>,
    /// Cursor color
    cursor_fg: Option<Color>,
    /// Selection color
    selection_bg: Option<Color>,
    /// Line number color
    line_number_fg: Option<Color>,
    /// Syntax highlighter for code coloring
    highlighter: Option<SyntaxHighlighter>,
    /// Find/Replace state
    find_replace: Option<FindReplaceState>,
    /// Match highlight color
    match_highlight_bg: Option<Color>,
    /// Current match highlight color
    current_match_bg: Option<Color>,
    /// CSS styling properties (id, classes)
    props: WidgetProps,
    /// Last known viewport height (lines visible), updated during render
    last_viewport_height: std::cell::Cell<usize>,
    /// Last known text width in columns, updated during render: where lines
    /// wrap when paging (0 before the first render: no wrapping)
    last_text_width: std::cell::Cell<u16>,
}

impl TextArea {
    /// Create a new empty text area
    pub fn new() -> Self {
        Self {
            edit: EditState::multi_line(),
            selecting: false,
            scroll: std::cell::Cell::new(0),
            scroll_row: std::cell::Cell::new(0),
            scroll_x: std::cell::Cell::new(0),
            show_line_numbers: false,
            wrap: true,
            focused: false,
            tab_width: 4,
            placeholder: None,
            min_height: 3,
            fg: None,
            bg: None,
            // Black on the white cursor, as Input draws it (#1007)
            cursor_fg: Some(Color::BLACK),
            selection_bg: Some(Color::rgb(50, 50, 150)),
            // Dimmed, so line numbers do not read as text (#1007)
            line_number_fg: Some(Color::rgb(128, 128, 128)),
            highlighter: None,
            find_replace: None,
            // Find matches on a background, the current one on a brighter
            // one, as before #271 (#1007)
            match_highlight_bg: Some(Color::rgb(100, 100, 0)),
            current_match_bg: Some(Color::rgb(255, 200, 0)),
            props: WidgetProps::new(),
            last_viewport_height: std::cell::Cell::new(10),
            last_text_width: std::cell::Cell::new(0),
        }
    }

    /// Create a TextArea pre-configured as a code editor with line numbers
    pub fn editor() -> Self {
        Self::new().line_numbers(true).wrap(true)
    }

    /// Set initial content
    pub fn content(mut self, text: impl Into<String>) -> Self {
        self.set_content(&text.into());
        self
    }

    /// Show/hide line numbers
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Enable/disable word wrap
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Set read-only mode
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.edit.set_read_only(read_only);
        self
    }

    /// Set focused state
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Set the tab width: the spaces `Tab` types, and the columns between
    /// the stops a tab in the text reaches (one at least)
    pub fn tab_width(mut self, width: usize) -> Self {
        self.tab_width = width;
        self.edit.set_tab_width(width);
        self
    }

    /// Set placeholder text
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Set maximum lines (0 = unlimited). Typed or pasted text that would
    /// go past it loses all its line breaks (at every cursor alike), and
    /// text set before is cut to it.
    pub fn max_lines(mut self, max: usize) -> Self {
        self.edit = std::mem::take(&mut self.edit).max_lines(max);
        self
    }

    /// Where edit times come from (the system clock by default), so a test
    /// can control how typing is grouped for undo
    pub fn clock(mut self, clock: impl Fn() -> std::time::Instant + Send + Sync + 'static) -> Self {
        self.edit = std::mem::take(&mut self.edit).clock(clock);
        self
    }

    /// Set minimum height in rows (0 = no constraint)
    ///
    /// Defaults to 3. A content-sized stack gives the TextArea at least this
    /// many rows when it has them, so it does not collapse to zero height;
    /// the TextArea draws and scrolls in the rows it is given.
    pub fn min_height(mut self, height: u16) -> Self {
        self.min_height = height;
        self
    }

    /// Set text color
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Set background color
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Set cursor color
    pub fn cursor_fg(mut self, color: Color) -> Self {
        self.cursor_fg = Some(color);
        self
    }

    /// Set selection background color
    pub fn selection_bg(mut self, color: Color) -> Self {
        self.selection_bg = Some(color);
        self
    }

    /// Set line number color
    pub fn line_number_fg(mut self, color: Color) -> Self {
        self.line_number_fg = Some(color);
        self
    }

    /// Set match highlight background color
    pub fn match_highlight_bg(mut self, color: Color) -> Self {
        self.match_highlight_bg = Some(color);
        self
    }

    /// Set current match highlight background color
    pub fn current_match_bg(mut self, color: Color) -> Self {
        self.current_match_bg = Some(color);
        self
    }

    /// Enable syntax highlighting for a language
    pub fn syntax(mut self, language: Language) -> Self {
        self.highlighter = Some(SyntaxHighlighter::new(language));
        self
    }

    /// Enable syntax highlighting with a custom theme
    pub fn syntax_with_theme(mut self, language: Language, theme: SyntaxTheme) -> Self {
        self.highlighter = Some(SyntaxHighlighter::with_theme(language, theme));
        self
    }
}

impl Default for TextArea {
    fn default() -> Self {
        Self::new()
    }
}

impl_styled_view!(TextArea);
impl_props_builders!(TextArea);

/// Create a new text area
pub fn textarea() -> TextArea {
    TextArea::new()
}

// KEEP HERE - Private implementation tests (all tests access private fields: edit, scroll, show_line_numbers, etc.)

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Key;

    #[test]
    fn test_textarea_new_creates_empty_editor() {
        let textarea = TextArea::new();
        assert_eq!(textarea.edit.lines(), [""]);
        assert_eq!(textarea.scroll.get(), 0);
        assert_eq!(textarea.scroll_x.get(), 0);
        assert!(!textarea.show_line_numbers);
        assert!(textarea.wrap); // wrap defaults to true for intuitive multi-line editing
        assert!(!textarea.edit.is_read_only());
        assert!(!textarea.focused);
        assert_eq!(textarea.tab_width, 4);
        assert!(textarea.placeholder.is_none());
        assert_eq!(textarea.min_height, 3); // min_height defaults to 3 to stay visible in layouts
    }

    #[test]
    fn test_textarea_default_trait() {
        let textarea = TextArea::default();
        assert_eq!(textarea.edit.line_count(), 1);
        assert_eq!(textarea.tab_width, 4);
    }

    #[test]
    fn test_textarea_content_builder() {
        let textarea = TextArea::new().content("Hello\nWorld");
        assert_eq!(textarea.edit.lines(), ["Hello", "World"]);
    }

    #[test]
    fn test_textarea_content_builder_single_line() {
        let textarea = TextArea::new().content("Single line");
        assert_eq!(textarea.edit.lines(), ["Single line"]);
    }

    #[test]
    fn test_textarea_line_numbers_builder() {
        let textarea = TextArea::new().line_numbers(true);
        assert!(textarea.show_line_numbers);

        let textarea = TextArea::new().line_numbers(false);
        assert!(!textarea.show_line_numbers);
    }

    #[test]
    fn test_textarea_wrap_builder() {
        let textarea = TextArea::new().wrap(true);
        assert!(textarea.wrap);

        let textarea = TextArea::new().wrap(false);
        assert!(!textarea.wrap);
    }

    #[test]
    fn test_textarea_read_only_builder() {
        let textarea = TextArea::new().read_only(true);
        assert!(textarea.edit.is_read_only());

        let textarea = TextArea::new().read_only(false);
        assert!(!textarea.edit.is_read_only());
    }

    #[test]
    fn test_textarea_focused_builder() {
        let textarea = TextArea::new().focused(true);
        assert!(textarea.focused);

        let textarea = TextArea::new().focused(false);
        assert!(!textarea.focused);
    }

    #[test]
    fn test_textarea_tab_width_builder() {
        let textarea = TextArea::new().tab_width(8);
        assert_eq!(textarea.tab_width, 8);

        let textarea = TextArea::new().tab_width(2);
        assert_eq!(textarea.tab_width, 2);
    }

    #[test]
    fn test_textarea_placeholder_builder() {
        let textarea = TextArea::new().placeholder("Enter text here");
        assert_eq!(textarea.placeholder, Some("Enter text here".to_string()));
    }

    #[test]
    fn test_textarea_max_lines_builder() {
        let mut textarea = TextArea::new().max_lines(2).focused(true);
        textarea.handle_key(&Key::Enter);
        textarea.handle_key(&Key::Enter);
        assert_eq!(textarea.line_count(), 2);

        let mut textarea = TextArea::new().max_lines(0).focused(true);
        textarea.handle_key(&Key::Enter);
        textarea.handle_key(&Key::Enter);
        assert_eq!(textarea.line_count(), 3);
    }

    #[test]
    fn test_textarea_min_height_builder() {
        let textarea = TextArea::new().min_height(10);
        assert_eq!(textarea.min_height, 10);

        let textarea = TextArea::new().min_height(0);
        assert_eq!(textarea.min_height, 0);
    }

    #[test]
    fn test_textarea_min_height_default() {
        let textarea = TextArea::new();
        assert_eq!(textarea.min_height, 3);
    }

    #[test]
    fn test_textarea_editor_constructor() {
        let editor = TextArea::editor();
        assert!(editor.show_line_numbers);
        assert!(editor.wrap);
        assert_eq!(editor.min_height, 3);
    }

    #[test]
    fn test_textarea_fg_builder() {
        let textarea = TextArea::new().fg(Color::RED);
        assert_eq!(textarea.fg, Some(Color::RED));
    }

    #[test]
    fn test_textarea_bg_builder() {
        let textarea = TextArea::new().bg(Color::BLUE);
        assert_eq!(textarea.bg, Some(Color::BLUE));
    }

    #[test]
    fn test_textarea_cursor_fg_builder() {
        let textarea = TextArea::new().cursor_fg(Color::GREEN);
        assert_eq!(textarea.cursor_fg, Some(Color::GREEN));
    }

    #[test]
    fn test_textarea_selection_bg_builder() {
        let textarea = TextArea::new().selection_bg(Color::YELLOW);
        assert_eq!(textarea.selection_bg, Some(Color::YELLOW));
    }

    #[test]
    fn test_textarea_line_number_fg_builder() {
        let textarea = TextArea::new().line_number_fg(Color::CYAN);
        assert_eq!(textarea.line_number_fg, Some(Color::CYAN));
    }

    #[test]
    fn test_textarea_match_highlight_bg_builder() {
        let textarea = TextArea::new().match_highlight_bg(Color::rgb(255, 255, 0));
        assert_eq!(textarea.match_highlight_bg, Some(Color::rgb(255, 255, 0)));
    }

    #[test]
    fn test_textarea_current_match_bg_builder() {
        let textarea = TextArea::new().current_match_bg(Color::rgb(0, 255, 255));
        assert_eq!(textarea.current_match_bg, Some(Color::rgb(0, 255, 255)));
    }

    #[test]
    fn test_textarea_syntax_builder() {
        let textarea = TextArea::new().syntax(Language::Rust);
        assert!(textarea.highlighter.is_some());
    }

    #[test]
    fn test_textarea_syntax_with_theme_builder() {
        let textarea = TextArea::new().syntax_with_theme(Language::Rust, SyntaxTheme::monokai());
        assert!(textarea.highlighter.is_some());
    }

    #[test]
    fn test_textarea_builder_chaining() {
        let textarea = TextArea::new()
            .content("Test content")
            .line_numbers(true)
            .wrap(true)
            .read_only(false)
            .focused(true)
            .tab_width(4)
            .placeholder("Placeholder")
            .max_lines(100)
            .fg(Color::WHITE)
            .bg(Color::BLACK);

        assert_eq!(textarea.edit.lines(), ["Test content"]);
        assert!(textarea.show_line_numbers);
        assert!(textarea.wrap);
        assert!(!textarea.edit.is_read_only());
        assert!(textarea.focused);
        assert_eq!(textarea.tab_width, 4);
        assert_eq!(textarea.placeholder, Some("Placeholder".to_string()));
        assert_eq!(textarea.fg, Some(Color::WHITE));
        assert_eq!(textarea.bg, Some(Color::BLACK));
    }

    #[test]
    fn test_textarea_handle_key_char() {
        let mut textarea = TextArea::new().focused(true);
        assert!(textarea.handle_key(&Key::Char('a')));
        assert_eq!(textarea.get_content(), "a");
        assert_eq!(textarea.cursor_position(), (0, 1));
    }

    #[test]
    fn test_textarea_handle_key_enter() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        textarea.set_cursor(0, 1);
        assert!(textarea.handle_key(&Key::Enter));
        assert_eq!(textarea.get_content(), "a\nb");
        assert_eq!(textarea.cursor_position(), (1, 0));
    }

    #[test]
    fn test_textarea_handle_key_tab() {
        let mut textarea = TextArea::new().tab_width(3).focused(true);
        assert!(textarea.handle_key(&Key::Tab));
        assert_eq!(textarea.get_content(), "   ");
        assert_eq!(textarea.cursor_position(), (0, 3));
    }

    #[test]
    fn test_textarea_handle_key_backspace() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        textarea.set_cursor(0, 2);
        assert!(textarea.handle_key(&Key::Backspace));
        assert_eq!(textarea.get_content(), "a");
        assert_eq!(textarea.cursor_position(), (0, 1));
    }

    #[test]
    fn test_textarea_handle_key_delete() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        assert!(textarea.handle_key(&Key::Delete));
        assert_eq!(textarea.get_content(), "b");
        assert_eq!(textarea.cursor_position(), (0, 0));
    }

    #[test]
    fn test_textarea_handle_key_left() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        textarea.set_cursor(0, 2);
        assert!(textarea.handle_key(&Key::Left));
        assert_eq!(textarea.cursor_position(), (0, 1));
    }

    #[test]
    fn test_textarea_handle_key_right() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        assert!(textarea.handle_key(&Key::Right));
        assert_eq!(textarea.cursor_position(), (0, 1));
    }

    #[test]
    fn test_textarea_handle_key_up() {
        let mut textarea = TextArea::new().content("ab\ncd").focused(true);
        textarea.set_cursor(1, 1);
        assert!(textarea.handle_key(&Key::Up));
        assert_eq!(textarea.cursor_position(), (0, 1));
    }

    #[test]
    fn test_textarea_handle_key_down() {
        let mut textarea = TextArea::new().content("ab\ncd").focused(true);
        textarea.set_cursor(0, 1);
        assert!(textarea.handle_key(&Key::Down));
        assert_eq!(textarea.cursor_position(), (1, 1));
    }

    #[test]
    fn test_textarea_handle_key_home() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        textarea.set_cursor(0, 2);
        assert!(textarea.handle_key(&Key::Home));
        assert_eq!(textarea.cursor_position(), (0, 0));
    }

    #[test]
    fn test_textarea_handle_key_end() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        assert!(textarea.handle_key(&Key::End));
        assert_eq!(textarea.cursor_position(), (0, 2));
    }

    #[test]
    fn test_textarea_handle_key_page_up() {
        let text: Vec<String> = (0..30).map(|i| i.to_string()).collect();
        let mut textarea = TextArea::new().content(text.join("\n")).focused(true);
        textarea.set_cursor(20, 0);
        assert!(textarea.handle_key(&Key::PageUp));
        assert_eq!(textarea.cursor_position(), (10, 0));
    }

    #[test]
    fn test_textarea_handle_key_page_down() {
        let text: Vec<String> = (0..30).map(|i| i.to_string()).collect();
        let mut textarea = TextArea::new().content(text.join("\n")).focused(true);
        assert!(textarea.handle_key(&Key::PageDown));
        assert_eq!(textarea.cursor_position(), (10, 0));
    }

    #[test]
    fn test_textarea_handle_key_unknown() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        assert!(!textarea.handle_key(&Key::Escape));
        assert_eq!(textarea.get_content(), "ab");
        assert_eq!(textarea.cursor_position(), (0, 0));
    }

    #[test]
    fn test_textarea_handle_key_f1() {
        let mut textarea = TextArea::new().content("ab").focused(true);
        assert!(!textarea.handle_key(&Key::F(1)));
        assert_eq!(textarea.get_content(), "ab");
        assert_eq!(textarea.cursor_position(), (0, 0));
    }

    #[test]
    fn test_textarea_default_selection_bg() {
        let textarea = TextArea::new();
        assert_eq!(textarea.selection_bg, Some(Color::rgb(50, 50, 150)));
    }

    #[test]
    fn test_textarea_empty_undo_and_redo() {
        let textarea = TextArea::new();
        assert!(!textarea.can_undo());
        assert!(!textarea.can_redo());
    }

    #[test]
    fn test_textarea_no_find_replace_by_default() {
        let textarea = TextArea::new();
        assert!(textarea.find_replace.is_none());
    }

    #[test]
    fn test_textarea_no_highlighter_by_default() {
        let textarea = TextArea::new();
        assert!(textarea.highlighter.is_none());
    }

    // --- handle_key_event: modifier-aware bindings ---

    use crate::event::KeyEvent;

    #[test]
    fn test_handle_key_event_not_focused_is_ignored() {
        let mut textarea = TextArea::new().content("hello");
        assert!(!textarea.handle_key_event(&KeyEvent::ctrl(Key::Char('f'))));
        assert!(!textarea.is_find_open());
    }

    #[test]
    fn test_handle_key_event_ctrl_f_opens_find() {
        let mut textarea = TextArea::new().content("hello").focused(true);
        assert!(textarea.handle_key_event(&KeyEvent::ctrl(Key::Char('f'))));
        assert!(textarea.is_find_open());
        assert_eq!(
            textarea.find_state().map(|s| s.mode),
            Some(FindReplaceMode::Find)
        );
    }

    #[test]
    fn test_handle_key_event_ctrl_h_opens_replace() {
        let mut textarea = TextArea::new().content("hello").focused(true);
        assert!(textarea.handle_key_event(&KeyEvent::ctrl(Key::Char('h'))));
        assert_eq!(
            textarea.find_state().map(|s| s.mode),
            Some(FindReplaceMode::Replace)
        );
    }

    #[test]
    fn test_handle_key_event_escape_closes_find() {
        let mut textarea = TextArea::new().content("hello").focused(true);
        textarea.open_find();
        assert!(textarea.is_find_open());
        assert!(textarea.handle_key_event(&KeyEvent::new(Key::Escape)));
        assert!(!textarea.is_find_open());
    }

    #[test]
    fn test_handle_key_event_escape_collapses_cursors() {
        let mut textarea = TextArea::new().content("aa\naa").focused(true);
        textarea.add_cursor_below();
        assert_eq!(textarea.cursor_count(), 2);
        // No find panel open, so Escape collapses secondary cursors.
        assert!(textarea.handle_key_event(&KeyEvent::new(Key::Escape)));
        assert_eq!(textarea.cursor_count(), 1);
    }

    #[test]
    fn test_handle_key_event_escape_without_state_is_ignored() {
        let mut textarea = TextArea::new().content("hello").focused(true);
        // No find panel, single cursor: nothing to do.
        assert!(!textarea.handle_key_event(&KeyEvent::new(Key::Escape)));
    }

    #[test]
    fn test_handle_key_event_ctrl_d_adds_cursor_on_next_occurrence() {
        let mut textarea = TextArea::new().content("foo foo").focused(true);
        // Cursor starts on the first "foo": the first press selects it, the
        // second adds the next one
        assert!(textarea.handle_key_event(&KeyEvent::ctrl(Key::Char('d'))));
        assert_eq!(textarea.cursor_count(), 1);
        assert_eq!(textarea.get_selection().as_deref(), Some("foo"));
        assert!(textarea.handle_key_event(&KeyEvent::ctrl(Key::Char('d'))));
        assert_eq!(textarea.cursor_count(), 2);
    }

    #[test]
    fn test_handle_key_event_f3_advances_current_match() {
        let mut textarea = TextArea::new().content("ab ab ab").focused(true);
        textarea.open_find();
        textarea.set_find_query("ab");
        assert_eq!(textarea.find_state().unwrap().current_match, Some(0));
        assert!(textarea.handle_key_event(&KeyEvent::new(Key::F(3))));
        assert_eq!(textarea.find_state().unwrap().current_match, Some(1));
    }

    #[test]
    fn test_handle_key_event_shift_f3_goes_backwards() {
        let mut textarea = TextArea::new().content("ab ab ab").focused(true);
        textarea.open_find();
        textarea.set_find_query("ab");
        // Shift+F3 from match 0 wraps to the last match.
        let mut event = KeyEvent::new(Key::F(3));
        event.shift = true;
        assert!(textarea.handle_key_event(&event));
        assert_eq!(textarea.find_state().unwrap().current_match, Some(2));
    }

    #[test]
    fn test_handle_key_event_ctrl_alt_down_adds_cursor_below() {
        let mut textarea = TextArea::new().content("aa\nbb").focused(true);
        let mut event = KeyEvent::ctrl(Key::Down);
        event.alt = true;
        assert!(textarea.handle_key_event(&event));
        assert_eq!(textarea.cursor_count(), 2);
    }

    #[test]
    fn test_handle_key_event_plain_char_delegates_to_insert() {
        let mut textarea = TextArea::new().focused(true);
        assert!(textarea.handle_key_event(&KeyEvent::new(Key::Char('x'))));
        assert_eq!(textarea.edit.lines(), ["x"]);
    }
}
