//! Simplest Revue example - Hello World
//!
//! Run with: cargo run --example hello_world

use revue::prelude::*;

pub fn main() -> Result<()> {
    // A stack gives each child the size of its content: one row per line.
    let view = vstack()
        .gap(1)
        .child(Text::heading("Hello, Revue!"))
        .child(Text::muted("A Vue-style TUI framework for Rust"))
        .child(Text::info("Press 'q' or Ctrl+C to quit"));

    App::builder().build().run(view, |event, _view, app| {
        if let Event::Key(key_event) = event {
            if key_event.key == Key::Char('q') {
                app.quit();
            }
        }
        false
    })
}
