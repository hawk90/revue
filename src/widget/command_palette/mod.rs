//! Command palette widget - Quick command search and execution
//!
//! This module provides a VS Code-style command palette for searching and executing
//! commands with fuzzy matching, keyboard navigation, and categorization.
//!
//! # Features
//!
//! | Feature | Description |
//!|---------|-------------|
//! | **Fuzzy Search** | Fuzzy matching on labels, descriptions, categories |
//! | **Keyboard Navigation** | Arrow keys (Ctrl+J and Ctrl+K with `handle_key_event`), Enter, Escape |
//! | **Categories** | Extra text to search; not drawn and not grouped |
//! | **Shortcuts** | Display keyboard shortcuts |
//! | **Icons** | Visual indicators |
//! | **Pinning** | Pinned commands rank higher |
//! | **Recent Commands** | Commands marked recent rank higher; the app marks them |
//!
//! # Quick Start
//!
//! ## Basic Command Palette
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let palette = command_palette()
//!     .command(Command::new("save", "Save File")
//!         .description("Save the current file")
//!         .shortcut("Ctrl+S"))
//!     .command(Command::new("open", "Open File")
//!         .description("Open a file")
//!         .shortcut("Ctrl+O"))
//!     .width(60)
//!     .max_visible(10);
//! // Hidden until shown; the first command is selected
//! assert!(!palette.is_visible());
//! assert_eq!(palette.selected_id(), Some("save"));
//! ```
//!
//! ## Command Execution
//!
//! A command carries no action: [`CommandPalette::execute`] returns the
//! selected command's ID and hides the palette, and the app runs the command.
//!
//! ```rust
//! use revue::widget::{Command, CommandPalette};
//!
//! let mut palette = CommandPalette::new();
//!
//! // Add commands
//! palette.add_command(Command::new("open", "Open File"));
//! palette.add_command(Command::new("quit", "Quit"));
//!
//! // Show palette
//! palette.show();
//!
//! // Handle user input: typing filters the list
//! palette.input('q');
//!
//! // Check for execution
//! if let Some(cmd_id) = palette.execute() {
//!     assert_eq!(cmd_id, "quit"); // the app runs its "quit" command here
//! }
//! assert!(!palette.is_visible());
//! ```
//!
//! # Command Options
//!
//! ```rust
//! use revue::widget::Command;
//!
//! let cmd = Command::new("format", "Format Code")
//!     .description("Format the current document")
//!     .shortcut("Shift+Alt+F")
//!     .category("Formatting")
//!     .icon('🎨')
//!     .pinned()     // Always show at top
//!     .recent();    // Mark as recently used
//! assert_eq!(cmd.category.as_deref(), Some("Formatting"));
//! assert!(cmd.pinned && cmd.recent);
//! ```
//!
//! # Command Matching
//!
//! The command palette uses fuzzy matching to find commands:
//!
//! - **Label matching**: `sav` matches `Save File`, and so does `sf` (the
//!   letters in order)
//! - **Description matching**: `disk` matches commands with "disk" in description
//! - **Category matching**: the category is searched last
//! - **Scoring**: only the label scores: letters in a row, at a word's or the
//!   label's start, or in the same case score more. An exact match scores no
//!   more than a prefix. Pinned (+50) and recent (+25) add to the score.
//!
//! The command ID is not searched.
//!
//! ```rust
//! use revue::widget::Command;
//!
//! let cmd = Command::new("save_file", "Save File").description("Save to disk");
//!
//! assert!(cmd.matches("save"));        // Label match
//! assert!(cmd.matches("file"));        // Label match
//! assert!(cmd.matches("sf"));          // Fuzzy: S_ave F_ile
//! assert!(cmd.matches("disk"));        // Description match
//! assert!(!cmd.matches("save_"));      // The ID is not searched
//! ```
//!
//! # Palette Styling
//!
//! ```rust
//! use revue::prelude::*;
//!
//! let palette = command_palette()
//!     .width(80)
//!     .max_visible(15)
//!     .placeholder("Type a command...")
//!     .title("Commands")
//!     .show_icons(true)
//!     .show_shortcuts(true);
//! assert_eq!(palette.get_query(), "");
//! ```

mod builders;
pub mod command;
mod filter;
mod input;
mod state;
mod view;

pub use command::*;

use crate::style::Color;
use crate::utils::Selection;
use crate::widget::traits::WidgetProps;
use crate::{impl_props_builders, impl_styled_view};

/// Command palette widget for quick command access
///
/// Provides a searchable command interface similar to VSCode's Ctrl+P
/// or Sublime Text's Command Palette.
#[derive(Clone)]
pub struct CommandPalette {
    /// All commands
    pub commands: Vec<Command>,
    /// Current search query
    pub query: String,
    /// Filtered command indices
    pub filtered: Vec<usize>,
    /// Selection state for filtered list (uses Selection utility)
    pub selection: Selection,
    /// Visible state
    pub visible: bool,
    /// Width
    pub width: u16,
    /// Max visible items
    pub max_visible: u16,
    /// Placeholder text
    pub placeholder: String,
    /// Title
    pub title: Option<String>,
    /// Show descriptions
    pub show_descriptions: bool,
    /// Show shortcuts
    pub show_shortcuts: bool,
    /// Show icons
    pub show_icons: bool,
    /// Colors
    pub bg_color: Color,
    /// Border color
    pub border_color: Color,
    /// Selected item background
    pub selected_bg: Color,
    /// Match highlight color
    pub match_color: Color,
    /// Widget properties
    pub props: WidgetProps,
}

impl_styled_view!(CommandPalette);
impl_props_builders!(CommandPalette);

/// Helper to create a command palette
pub fn command_palette() -> CommandPalette {
    CommandPalette::new()
}

#[cfg(test)]
mod tests;
