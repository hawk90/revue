//! Text Editor Example - Demonstrates TextArea widget with full features
//!
//! A full-featured text editor showing TextArea, StatusBar, and vim-like keybindings.
//!
//! Run with: cargo run --example text_editor

use revue::prelude::*;

/// Editor mode
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Normal,
    Insert,
    Visual,
    Command,
}

impl Mode {
    fn name(&self) -> &str {
        match self {
            Mode::Normal => "NORMAL",
            Mode::Insert => "INSERT",
            Mode::Visual => "VISUAL",
            Mode::Command => "COMMAND",
        }
    }

    fn color(&self) -> Color {
        match self {
            Mode::Normal => Color::BLUE,
            Mode::Insert => Color::GREEN,
            Mode::Visual => Color::MAGENTA,
            Mode::Command => Color::YELLOW,
        }
    }
}

/// Text editor application state
struct TextEditor {
    /// Current mode
    mode: Mode,
    /// File name
    filename: String,
    /// Editor lines
    lines: Vec<String>,
    /// Cursor row (0-indexed)
    cursor_row: usize,
    /// Cursor column (0-indexed)
    cursor_col: usize,
    /// Scroll offset
    scroll_offset: usize,
    /// Visual selection start (row, col)
    visual_start: Option<(usize, usize)>,
    /// Command input
    command_input: String,
    /// Status message
    status_message: String,
    /// Modified flag
    modified: bool,
    /// Clipboard content
    clipboard: String,
    /// Undo stack
    undo_stack: Vec<Vec<String>>,
    /// Redo stack
    redo_stack: Vec<Vec<String>>,
    /// Search query
    search_query: String,
    /// Search matches (row, col)
    search_matches: Vec<(usize, usize)>,
    /// Current search match index
    search_index: usize,
    /// Show line numbers
    show_line_numbers: bool,
    /// Word wrap enabled
    word_wrap: bool,
    /// `q` or `:q` asked to quit; `main` quits the app
    quit_requested: bool,
}

impl TextEditor {
    fn new() -> Self {
        let sample_text = r#"//! Welcome to the Revue Text Editor
//!
//! This is a demonstration of the TextArea widget with vim-like keybindings.

use revue::prelude::*;

fn main() -> Result<()> {
    // Create a simple application
    let mut app = App::builder()
        .style("styles.css")
        .hot_reload(true)
        .build();

    // Create a view with styling
    let view = vstack()
        .child(Text::new("Hello, World!").fg(Color::CYAN))
        .child(Text::new("Press 'q' to quit").fg(Color::GRAY));

    // Run the application
    app.run(&view)
}

// Key bindings:
// - Normal mode: h/j/k/l to move, i to insert, v for visual
// - Insert mode: type text, Escape to return to normal
// - Visual mode: select text, y to yank, d to delete
// - Command mode: :w to save, :q to quit, :wq to save and quit

// TODO: Add syntax highlighting
// NOTE: This is a demo application

fn helper_function() {
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().sum();
    println!("Sum: {}", sum);
}

struct Config {
    theme: String,
    tab_size: usize,
    show_whitespace: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            tab_size: 4,
            show_whitespace: false,
        }
    }
}
"#;

        let lines: Vec<String> = sample_text.lines().map(String::from).collect();

        Self {
            mode: Mode::Normal,
            filename: "untitled.rs".into(),
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_offset: 0,
            visual_start: None,
            command_input: String::new(),
            status_message: "Press 'i' to insert, ':' for commands, 'q' to quit".into(),
            modified: false,
            clipboard: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            search_query: String::new(),
            search_matches: Vec::new(),
            search_index: 0,
            show_line_numbers: true,
            word_wrap: false,
            quit_requested: false,
        }
    }

    fn current_line(&self) -> &str {
        self.lines
            .get(self.cursor_row)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    fn current_line_len(&self) -> usize {
        self.current_line().chars().count()
    }

    /// Convert char index to byte index for a string
    fn char_to_byte_index(s: &str, char_idx: usize) -> usize {
        s.char_indices()
            .nth(char_idx)
            .map(|(i, _)| i)
            .unwrap_or(s.len())
    }

    /// Safely remove char at char index
    fn remove_char_at(line: &mut String, char_idx: usize) {
        if let Some((byte_idx, ch)) = line.char_indices().nth(char_idx) {
            line.replace_range(byte_idx..byte_idx + ch.len_utf8(), "");
        }
    }

    /// Safely insert char at char index
    fn insert_char_at(line: &mut String, char_idx: usize, ch: char) {
        let byte_idx = Self::char_to_byte_index(line, char_idx);
        line.insert(byte_idx, ch);
    }

    /// Safely insert string at char index
    fn insert_str_at(line: &mut String, char_idx: usize, s: &str) {
        let byte_idx = Self::char_to_byte_index(line, char_idx);
        line.insert_str(byte_idx, s);
    }

    /// Safely split off at char index
    fn split_off_at(line: &mut String, char_idx: usize) -> String {
        let byte_idx = Self::char_to_byte_index(line, char_idx);
        line.split_off(byte_idx)
    }

    /// Get substring from start to char index (exclusive)
    fn substr_before(s: &str, char_idx: usize) -> &str {
        let byte_idx = Self::char_to_byte_index(s, char_idx);
        &s[..byte_idx]
    }

    /// Get substring from char index to end
    fn substr_from(s: &str, char_idx: usize) -> &str {
        let byte_idx = Self::char_to_byte_index(s, char_idx);
        &s[byte_idx..]
    }

    /// Get substring between two char indices (inclusive end)
    fn substr_range(s: &str, start_char: usize, end_char: usize) -> String {
        s.chars()
            .skip(start_char)
            .take(end_char - start_char + 1)
            .collect()
    }

    fn save_undo(&mut self) {
        self.undo_stack.push(self.lines.clone());
        self.redo_stack.clear();
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.lines.clone());
            self.lines = prev;
            self.status_message = "Undo".into();
            self.clamp_cursor();
        } else {
            self.status_message = "Nothing to undo".into();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.lines.clone());
            self.lines = next;
            self.status_message = "Redo".into();
            self.clamp_cursor();
        } else {
            self.status_message = "Nothing to redo".into();
        }
    }

    fn clamp_cursor(&mut self) {
        self.cursor_row = self.cursor_row.min(self.lines.len().saturating_sub(1));
        self.cursor_col = self.cursor_col.min(self.current_line_len());
    }

    fn ensure_visible(&mut self, visible_lines: usize) {
        if self.cursor_row < self.scroll_offset {
            self.scroll_offset = self.cursor_row;
        } else if self.cursor_row >= self.scroll_offset + visible_lines {
            self.scroll_offset = self.cursor_row - visible_lines + 1;
        }
    }

    fn handle_key(&mut self, key: &Key) -> bool {
        match self.mode {
            Mode::Normal => self.handle_normal_mode(key),
            Mode::Insert => self.handle_insert_mode(key),
            Mode::Visual => self.handle_visual_mode(key),
            Mode::Command => self.handle_command_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: &Key) -> bool {
        match key {
            // Movement
            Key::Char('h') | Key::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
                true
            }
            Key::Char('j') | Key::Down => {
                if self.cursor_row < self.lines.len().saturating_sub(1) {
                    self.cursor_row += 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Char('k') | Key::Up => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Char('l') | Key::Right => {
                if self.cursor_col < self.current_line_len() {
                    self.cursor_col += 1;
                }
                true
            }
            Key::Char('0') | Key::Home => {
                self.cursor_col = 0;
                true
            }
            Key::Char('$') | Key::End => {
                self.cursor_col = self.current_line_len();
                true
            }
            Key::Char('g') => {
                self.cursor_row = 0;
                self.cursor_col = 0;
                self.status_message = "Top of file".into();
                true
            }
            Key::Char('G') => {
                self.cursor_row = self.lines.len().saturating_sub(1);
                self.cursor_col = 0;
                self.status_message = "Bottom of file".into();
                true
            }
            Key::Char('w') => {
                // Word forward
                let line = self.current_line();
                // Collect chars for O(1) access
                let chars: Vec<char> = line.chars().collect();
                let mut col = self.cursor_col;
                // Skip current word
                while col < chars.len() && !chars.get(col).is_none_or(|c| c.is_whitespace()) {
                    col += 1;
                }
                // Skip whitespace
                while col < chars.len() && chars.get(col).is_some_and(|c| c.is_whitespace()) {
                    col += 1;
                }
                if col >= chars.len() && self.cursor_row < self.lines.len() - 1 {
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                } else {
                    self.cursor_col = col;
                }
                true
            }
            Key::Char('b') => {
                // Word backward
                if self.cursor_col == 0 && self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self.current_line_len();
                } else {
                    let line = self.current_line();
                    // Collect chars for O(1) access
                    let chars: Vec<char> = line.chars().collect();
                    let mut col = self.cursor_col.saturating_sub(1);
                    // Skip whitespace
                    while col > 0 && chars.get(col).is_some_and(|c| c.is_whitespace()) {
                        col -= 1;
                    }
                    // Skip word
                    while col > 0
                        && !chars
                            .get(col.saturating_sub(1))
                            .is_none_or(|c| c.is_whitespace())
                    {
                        col -= 1;
                    }
                    self.cursor_col = col;
                }
                true
            }

            // Mode switches
            Key::Char('i') => {
                self.mode = Mode::Insert;
                self.status_message = "-- INSERT --".into();
                true
            }
            Key::Char('a') => {
                self.mode = Mode::Insert;
                if self.cursor_col < self.current_line_len() {
                    self.cursor_col += 1;
                }
                self.status_message = "-- INSERT --".into();
                true
            }
            Key::Char('A') => {
                self.mode = Mode::Insert;
                self.cursor_col = self.current_line_len();
                self.status_message = "-- INSERT --".into();
                true
            }
            Key::Char('o') => {
                self.save_undo();
                self.cursor_row += 1;
                self.lines.insert(self.cursor_row, String::new());
                self.cursor_col = 0;
                self.mode = Mode::Insert;
                self.modified = true;
                self.status_message = "-- INSERT --".into();
                true
            }
            Key::Char('O') => {
                self.save_undo();
                self.lines.insert(self.cursor_row, String::new());
                self.cursor_col = 0;
                self.mode = Mode::Insert;
                self.modified = true;
                self.status_message = "-- INSERT --".into();
                true
            }
            Key::Char('v') => {
                self.mode = Mode::Visual;
                self.visual_start = Some((self.cursor_row, self.cursor_col));
                self.status_message = "-- VISUAL --".into();
                true
            }
            Key::Char(':') => {
                self.mode = Mode::Command;
                self.command_input.clear();
                self.status_message = ":".into();
                true
            }
            Key::Char('/') => {
                self.mode = Mode::Command;
                self.command_input.clear();
                self.status_message = "/".into();
                true
            }

            // Editing
            Key::Char('x') => {
                self.save_undo();
                if !self.current_line().is_empty() && self.cursor_col < self.current_line_len() {
                    let line = &mut self.lines[self.cursor_row];
                    self.clipboard = line
                        .chars()
                        .nth(self.cursor_col)
                        .map(|c| c.to_string())
                        .unwrap_or_default();
                    Self::remove_char_at(line, self.cursor_col);
                    self.modified = true;
                    self.clamp_cursor();
                }
                true
            }
            Key::Char('d') => {
                // Delete line (dd would need multi-key handling)
                self.save_undo();
                if !self.lines.is_empty() {
                    self.clipboard = self.lines.remove(self.cursor_row);
                    if self.lines.is_empty() {
                        self.lines.push(String::new());
                    }
                    self.modified = true;
                    self.clamp_cursor();
                    self.status_message = "Line deleted".into();
                }
                true
            }
            Key::Char('y') => {
                // Yank line
                self.clipboard = self.current_line().to_string();
                self.status_message = "Line yanked".into();
                true
            }
            Key::Char('p') => {
                // Paste after
                if !self.clipboard.is_empty() {
                    self.save_undo();
                    if self.clipboard.contains('\n')
                        || !self.lines[self.cursor_row].contains(&self.clipboard)
                    {
                        self.cursor_row += 1;
                        self.lines.insert(self.cursor_row, self.clipboard.clone());
                    } else {
                        let col = self.cursor_col + 1;
                        Self::insert_str_at(&mut self.lines[self.cursor_row], col, &self.clipboard);
                        self.cursor_col = col + self.clipboard.chars().count() - 1;
                    }
                    self.modified = true;
                    self.status_message = "Pasted".into();
                }
                true
            }
            Key::Char('P') => {
                // Paste before
                if !self.clipboard.is_empty() {
                    self.save_undo();
                    self.lines.insert(self.cursor_row, self.clipboard.clone());
                    self.modified = true;
                    self.status_message = "Pasted".into();
                }
                true
            }
            Key::Char('u') => {
                self.undo();
                true
            }
            Key::Char('r') if key == &Key::Char('r') => {
                // Ctrl+R for redo (simplified)
                self.redo();
                true
            }
            Key::Char('n') => {
                // Next search match
                if !self.search_matches.is_empty() {
                    self.search_index = (self.search_index + 1) % self.search_matches.len();
                    let (row, col) = self.search_matches[self.search_index];
                    self.cursor_row = row;
                    self.cursor_col = col;
                    self.status_message = format!(
                        "Match {}/{}",
                        self.search_index + 1,
                        self.search_matches.len()
                    );
                }
                true
            }
            Key::Char('N') => {
                // Previous search match
                if !self.search_matches.is_empty() {
                    self.search_index = if self.search_index == 0 {
                        self.search_matches.len() - 1
                    } else {
                        self.search_index - 1
                    };
                    let (row, col) = self.search_matches[self.search_index];
                    self.cursor_row = row;
                    self.cursor_col = col;
                    self.status_message = format!(
                        "Match {}/{}",
                        self.search_index + 1,
                        self.search_matches.len()
                    );
                }
                true
            }
            Key::Char('q') => {
                // Like :q, which refuses while there are unsaved changes
                self.execute_command("q");
                true
            }

            _ => false,
        }
    }

    fn handle_insert_mode(&mut self, key: &Key) -> bool {
        match key {
            Key::Escape => {
                self.mode = Mode::Normal;
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
                self.status_message = "".into();
                true
            }
            Key::Char(c) => {
                self.save_undo();
                Self::insert_char_at(&mut self.lines[self.cursor_row], self.cursor_col, *c);
                self.cursor_col += 1;
                self.modified = true;
                true
            }
            Key::Enter => {
                self.save_undo();
                let rest = Self::split_off_at(&mut self.lines[self.cursor_row], self.cursor_col);
                self.cursor_row += 1;
                self.lines.insert(self.cursor_row, rest);
                self.cursor_col = 0;
                self.modified = true;
                true
            }
            Key::Backspace => {
                self.save_undo();
                if self.cursor_col > 0 {
                    Self::remove_char_at(&mut self.lines[self.cursor_row], self.cursor_col - 1);
                    self.cursor_col -= 1;
                    self.modified = true;
                } else if self.cursor_row > 0 {
                    let current = self.lines.remove(self.cursor_row);
                    self.cursor_row -= 1;
                    self.cursor_col = self.lines[self.cursor_row].chars().count();
                    self.lines[self.cursor_row].push_str(&current);
                    self.modified = true;
                }
                true
            }
            Key::Delete => {
                self.save_undo();
                if self.cursor_col < self.current_line_len() {
                    Self::remove_char_at(&mut self.lines[self.cursor_row], self.cursor_col);
                    self.modified = true;
                } else if self.cursor_row < self.lines.len() - 1 {
                    let next = self.lines.remove(self.cursor_row + 1);
                    self.lines[self.cursor_row].push_str(&next);
                    self.modified = true;
                }
                true
            }
            Key::Tab => {
                self.save_undo();
                Self::insert_str_at(&mut self.lines[self.cursor_row], self.cursor_col, "    ");
                self.cursor_col += 4;
                self.modified = true;
                true
            }
            Key::Up => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Down => {
                if self.cursor_row < self.lines.len() - 1 {
                    self.cursor_row += 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
                true
            }
            Key::Right => {
                if self.cursor_col < self.current_line_len() {
                    self.cursor_col += 1;
                }
                true
            }
            Key::Home => {
                self.cursor_col = 0;
                true
            }
            Key::End => {
                self.cursor_col = self.current_line_len();
                true
            }
            _ => false,
        }
    }

    fn handle_visual_mode(&mut self, key: &Key) -> bool {
        match key {
            Key::Escape => {
                self.mode = Mode::Normal;
                self.visual_start = None;
                self.status_message = "".into();
                true
            }
            Key::Char('h') | Key::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
                true
            }
            Key::Char('j') | Key::Down => {
                if self.cursor_row < self.lines.len() - 1 {
                    self.cursor_row += 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Char('k') | Key::Up => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.clamp_cursor();
                }
                true
            }
            Key::Char('l') | Key::Right => {
                if self.cursor_col < self.current_line_len() {
                    self.cursor_col += 1;
                }
                true
            }
            Key::Char('y') => {
                // Yank selection
                if let Some((start_row, start_col)) = self.visual_start {
                    let (end_row, end_col) = (self.cursor_row, self.cursor_col);
                    let (sr, sc, er, ec) = if (start_row, start_col) <= (end_row, end_col) {
                        (start_row, start_col, end_row, end_col)
                    } else {
                        (end_row, end_col, start_row, start_col)
                    };

                    if sr == er {
                        let line_char_len = self.lines[sr].chars().count();
                        self.clipboard = Self::substr_range(
                            &self.lines[sr],
                            sc,
                            ec.min(line_char_len.saturating_sub(1)),
                        );
                    } else {
                        let mut selected = String::new();
                        for (row, line) in self.lines.iter().enumerate().take(er + 1).skip(sr) {
                            if row == sr {
                                selected.push_str(Self::substr_from(line, sc));
                            } else if row == er {
                                let line_char_len = line.chars().count();
                                selected.push_str(Self::substr_before(
                                    line,
                                    (ec + 1).min(line_char_len),
                                ));
                            } else {
                                selected.push_str(line);
                            }
                            if row < er {
                                selected.push('\n');
                            }
                        }
                        self.clipboard = selected;
                    }
                    self.status_message = "Yanked".into();
                }
                self.mode = Mode::Normal;
                self.visual_start = None;
                true
            }
            Key::Char('d') => {
                // Delete selection
                self.save_undo();
                // Simplified: just delete lines
                if let Some((start_row, _)) = self.visual_start {
                    let (sr, er) = if start_row <= self.cursor_row {
                        (start_row, self.cursor_row)
                    } else {
                        (self.cursor_row, start_row)
                    };

                    let deleted: Vec<String> = self.lines.drain(sr..=er).collect();
                    self.clipboard = deleted.join("\n");

                    if self.lines.is_empty() {
                        self.lines.push(String::new());
                    }
                    self.cursor_row = sr.min(self.lines.len() - 1);
                    self.cursor_col = 0;
                    self.modified = true;
                    self.status_message = "Deleted".into();
                }
                self.mode = Mode::Normal;
                self.visual_start = None;
                true
            }
            _ => false,
        }
    }

    fn handle_command_mode(&mut self, key: &Key) -> bool {
        match key {
            Key::Escape => {
                self.mode = Mode::Normal;
                self.command_input.clear();
                self.status_message = "".into();
                true
            }
            Key::Enter => {
                let cmd = self.command_input.clone();
                self.mode = Mode::Normal;
                self.command_input.clear();

                if self.status_message.starts_with('/') {
                    // Search
                    self.search_query = cmd.clone();
                    self.search_matches.clear();
                    for (row, line) in self.lines.iter().enumerate() {
                        let mut start = 0;
                        while let Some(pos) = line[start..].find(&cmd) {
                            self.search_matches.push((row, start + pos));
                            start += pos + 1;
                        }
                    }
                    if self.search_matches.is_empty() {
                        self.status_message = format!("Pattern not found: {}", cmd);
                    } else {
                        self.search_index = 0;
                        let (row, col) = self.search_matches[0];
                        self.cursor_row = row;
                        self.cursor_col = col;
                        self.status_message = format!("{} matches", self.search_matches.len());
                    }
                } else {
                    // Execute command
                    self.execute_command(&cmd);
                }
                true
            }
            Key::Char(c) => {
                self.command_input.push(*c);
                self.status_message = if self.status_message.starts_with('/') {
                    format!("/{}", self.command_input)
                } else {
                    format!(":{}", self.command_input)
                };
                true
            }
            Key::Backspace => {
                self.command_input.pop();
                self.status_message = if self.status_message.starts_with('/') {
                    format!("/{}", self.command_input)
                } else {
                    format!(":{}", self.command_input)
                };
                true
            }
            _ => false,
        }
    }

    fn execute_command(&mut self, cmd: &str) {
        match cmd.trim() {
            "w" => {
                self.status_message =
                    format!("\"{}\" written ({} lines)", self.filename, self.lines.len());
                self.modified = false;
            }
            "q" => {
                if self.modified {
                    self.status_message = "No write since last change (use :q! to override)".into();
                } else {
                    self.quit_requested = true;
                }
            }
            "q!" => {
                self.quit_requested = true;
            }
            "wq" | "x" => {
                self.status_message = format!("\"{}\" written, quitting...", self.filename);
                self.modified = false;
                self.quit_requested = true;
            }
            "set number" | "set nu" => {
                self.show_line_numbers = true;
                self.status_message = "Line numbers enabled".into();
            }
            "set nonumber" | "set nonu" => {
                self.show_line_numbers = false;
                self.status_message = "Line numbers disabled".into();
            }
            "set wrap" => {
                self.word_wrap = true;
                self.status_message = "Word wrap enabled".into();
            }
            "set nowrap" => {
                self.word_wrap = false;
                self.status_message = "Word wrap disabled".into();
            }
            _ if cmd.starts_with("e ") => {
                let file = cmd[2..].trim();
                self.filename = file.to_string();
                self.status_message = format!("\"{}\" opened", file);
            }
            _ => {
                self.status_message = format!("Unknown command: {}", cmd);
            }
        }
    }

    /// The gutter text for a line, and how many columns it takes.
    fn render_line_number(&self, line_num: usize) -> (Text, u16) {
        if self.show_line_numbers {
            let width = self.lines.len().to_string().len();
            let label = format!("{:>width$} ", line_num, width = width);
            let cols = cols(&label);
            (Text::new(label).fg(Color::rgb(100, 100, 100)), cols)
        } else {
            (Text::new(""), 0)
        }
    }

    #[allow(dead_code)]
    fn is_in_visual_selection(&self, row: usize, col: usize) -> bool {
        if self.mode != Mode::Visual {
            return false;
        }
        let Some((start_row, start_col)) = self.visual_start else {
            return false;
        };
        let (end_row, end_col) = (self.cursor_row, self.cursor_col);

        let (sr, sc, er, ec) = if (start_row, start_col) <= (end_row, end_col) {
            (start_row, start_col, end_row, end_col)
        } else {
            (end_row, end_col, start_row, start_col)
        };

        if row < sr || row > er {
            return false;
        }
        if row == sr && row == er {
            col >= sc && col <= ec
        } else if row == sr {
            col >= sc
        } else if row == er {
            col <= ec
        } else {
            true
        }
    }
}

impl View for TextEditor {
    fn render(&self, ctx: &mut RenderContext) {
        // Header, status and help take a row each; the border takes two.
        let visible_lines = ctx.area.height.saturating_sub(5) as usize;

        // A stack sizes the children it was not told the size of to their
        // content. The pieces that hug their text are spelled out with
        // `child_sized` anyway; the editor body and the status message take
        // the rest of their stack with `child_flex`.

        // Header
        let modified_indicator = if self.modified { " [+]" } else { "" };
        let title = format!(" {} ", self.filename);
        let header = hstack()
            .child_sized(
                Text::new(&title)
                    .fg(Color::WHITE)
                    .bg(Color::rgb(50, 50, 50)),
                cols(&title),
            )
            .child_sized(
                Text::new(modified_indicator).fg(Color::YELLOW),
                cols(modified_indicator),
            )
            .child(
                Text::new(format!("  {} lines  ", self.lines.len())).fg(Color::rgb(100, 100, 100)),
            );

        // Editor content
        let mut content = vstack();
        let start = self.scroll_offset;
        let end = (start + visible_lines).min(self.lines.len());

        for row in start..end {
            let line = &self.lines[row];
            let (line_num, gutter) = self.render_line_number(row + 1);

            // Build line with cursor and selection highlighting
            let mut line_content = String::new();
            let is_cursor_row = row == self.cursor_row;

            for ch in line.chars() {
                line_content.push(ch);
            }

            // Show cursor position
            let line_char_len = line.chars().count();
            let text = if is_cursor_row && self.mode == Mode::Normal {
                // Highlight cursor position
                let before = Self::substr_before(line, self.cursor_col.min(line_char_len));
                // Use skip().next() for O(n) instead of O(n²) with .chars().nth()
                let cursor_char = line.chars().nth(self.cursor_col).unwrap_or(' ');
                let after = if self.cursor_col < line_char_len {
                    Self::substr_from(line, self.cursor_col + 1)
                } else {
                    ""
                };

                hstack()
                    .child_sized(line_num, gutter)
                    .child_sized(Text::new(before), cols(before))
                    .child_sized(
                        Text::new(cursor_char.to_string())
                            .fg(Color::BLACK)
                            .bg(Color::WHITE),
                        cols(&cursor_char.to_string()),
                    )
                    .child(Text::new(after))
            } else if is_cursor_row && self.mode == Mode::Insert {
                // Insert mode cursor (line)
                let before = Self::substr_before(line, self.cursor_col.min(line_char_len));
                let after = Self::substr_from(line, self.cursor_col.min(line_char_len));

                hstack()
                    .child_sized(line_num, gutter)
                    .child_sized(Text::new(before), cols(before))
                    .child_sized(Text::new("|").fg(Color::CYAN), 1)
                    .child(Text::new(after))
            } else {
                hstack()
                    .child_sized(line_num, gutter)
                    .child(Text::new(line))
            };

            content = content.child_sized(text, 1);
        }

        // Status line
        let mode_label = format!(" {} ", self.mode.name());
        let mode_cols = cols(&mode_label);
        let mode_indicator = Text::new(mode_label)
            .fg(Color::BLACK)
            .bg(self.mode.color())
            .bold();

        let file_label = format!(" {} ", self.filename);
        let file_cols = cols(&file_label);
        let file_info = Text::new(file_label);

        let position_label = format!(" {}:{} ", self.cursor_row + 1, self.cursor_col + 1);
        let position_cols = cols(&position_label);
        let position = Text::new(position_label);

        let percent = if self.lines.is_empty() {
            "Top".to_string()
        } else {
            let pct = (self.cursor_row * 100) / self.lines.len().max(1);
            if pct == 0 {
                "Top".to_string()
            } else if pct >= 99 {
                "Bot".to_string()
            } else {
                format!("{}%", pct)
            }
        };

        let percent_label = format!(" {} ", percent);
        let percent_cols = cols(&percent_label);
        let status_line = hstack()
            .child_sized(mode_indicator, mode_cols)
            .child_sized(file_info, file_cols)
            .child_flex(
                Text::new(&self.status_message).fg(Color::rgb(180, 180, 180)),
                1.0,
            )
            .child_sized(
                Text::new(percent_label).fg(Color::rgb(100, 100, 100)),
                percent_cols,
            )
            .child_sized(position, position_cols);

        // Help line
        let help = if self.mode == Mode::Normal {
            "i: Insert | v: Visual | :: Command | /: Search | hjkl: Move | u: Undo | q: Quit"
        } else if self.mode == Mode::Insert {
            "Esc: Normal mode | Arrow keys: Move | Enter: New line | Backspace: Delete"
        } else if self.mode == Mode::Visual {
            "Esc: Cancel | hjkl: Select | y: Yank | d: Delete"
        } else {
            "Enter: Execute | Esc: Cancel"
        };

        let help_line = Text::new(help).fg(Color::rgb(80, 80, 80));

        // Main layout
        vstack()
            .child_sized(header, 1)
            .child_flex(Border::single().child(content), 1.0)
            .child_sized(status_line, 1)
            .child_sized(help_line, 1)
            .render(ctx);
    }
}

/// Terminal columns `s` takes up.
fn cols(s: &str) -> u16 {
    revue::utils::unicode::display_width(s) as u16
}

pub fn main() -> Result<()> {
    let mut app = App::builder().build();
    let editor = TextEditor::new();

    app.run(editor, |event, editor, app| {
        let Event::Key(key_event) = event else {
            return false;
        };
        editor.ensure_visible(18);
        let redraw = editor.handle_key(&key_event.key);
        if editor.quit_requested {
            app.quit();
        }
        redraw
    })
}
