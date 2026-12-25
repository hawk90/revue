# Getting Started with Revue

This tutorial will get you up and running with Revue in 5 minutes.

## Prerequisites

- Rust 1.95 or later
- A terminal that supports 256 colors (most modern terminals)

## Installation

Add Revue to your `Cargo.toml`:

```toml
[dependencies]
revue = "3"
```

## Your First App

Create a simple "Hello, World!" application:

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder().build();

    app.run(HelloWorld, |event, _view, app| {
        if let Event::Key(k) = event {
            if matches!(k.key, Key::Char('q') | Key::Escape) {
                app.quit();
            }
        }
        true
    })
}

struct HelloWorld;

impl View for HelloWorld {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child(Text::new("Hello, World!").bold())
            .child(Text::muted("Press 'q' to quit"))
            .render(ctx);
    }
}
```

Run your app:

```bash
cargo run
```

## Understanding the Basics

### The App Builder

Every Revue app starts with `App::builder()`:

```rust
let mut app = App::builder()
    .style("styles.css")  // Load CSS file
    .hot_reload(true)     // Reload the CSS on change (`hot-reload` feature)
    .build();
```

#### Available Builder Methods

| Method | Description | Example |
|--------|-------------|---------|
| `.style(path)` | Load CSS from file | `.style("styles.css")` |
| `.css(string)` | Add inline CSS | `.css(".box { color: red; }")` |
| `.hot_reload(bool)` | Enable CSS hot reload (`hot-reload` feature) | `.hot_reload(true)` |
| `.devtools(bool)` | Set the devtools flag (`is_devtools_enabled()`) | `.devtools(true)` |
| `.mouse_capture(bool)` | Enable mouse events | `.mouse_capture(true)` |
| `.plugin(plugin)` | Register a plugin | `.plugin(LoggerPlugin::new())` |
| `.build()` | Create the App instance | `.build()` |

See the [App Builder Guide](../guides/app-builder.md) for complete documentation.

### Views and Widgets

Views are the building blocks of your UI. Revue provides 100+ built-in widgets:

```rust
// Text display
Text::new("Hello").bold()

// Layout containers
vstack()                       // Vertical stack
    .child(Text::new("Top"))
    .child(Text::new("Bottom"))

hstack()                       // Horizontal stack
    .gap(2)
    .child(Text::new("Left"))
    .child(Text::new("Right"))

// Interactive widgets
Button::primary("Click Me")
Input::new().placeholder("Enter text...")
Checkbox::new("Enable feature").checked(true)
```

#### How a stack sizes its children

A child added with `.child(...)` takes the size of its **content**: one row
for a line of text, its content plus the frame for a `Border`. So
`vstack().child(Text::new("Top")).child(Text::new("Bottom"))` puts "Bottom"
right under "Top". Widgets that have no natural size along the stack's axis -
a list, a table, a text field's width in an `hstack` - share whatever the
others leave.

```rust
// Say exactly how many rows (vstack) or columns (hstack) a child gets,
// or let a child take the rest of the space with `child_flex`
vstack()
    .child_sized(Text::new("Header"), 1)
    .child_flex(body, 1.0)             // takes what is left
    .child_sized(Text::new("Footer"), 1)

// The 2.x rule - every unsized child gets an equal share - is one call away
vstack()
    .content_sized(false)
    .child(Text::new("Top"))
    .child(Text::new("Bottom"))      // halfway down the screen
```

### Handling Events

Use `app.run()` to respond to events:

```rust
app.run(view, |event, view, app| {
    match event {
        Event::Key(key_event) => match key_event.key {
            Key::Char('q') | Key::Escape => {
                app.quit();           // Request the app to exit
                true
            }
            Key::Up => {
                view.move_up();
                true                  // Return true to redraw
            }
            _ => true,
        },
        _ => false,
    }
})
```

## Next Steps

- [App Builder Guide](../guides/app-builder.md) - Complete App Builder API reference
- [Counter App Tutorial](./02-counter.md) - Build an interactive counter
- [Todo App Tutorial](./03-todo.md) - Create a full-featured todo list
- [Styling Guide](../guides/styling.md) - Learn about CSS-like styling

## Quick Reference

### Common Widgets

| Widget | Description | Example |
|--------|-------------|---------|
| `Text` | Display text | `Text::new("Hello").bold()` |
| `Button` | Clickable button | `Button::primary("Submit")` |
| `Input` | Text input | `Input::new().placeholder("...")` |
| `Progress` | Progress bar | `Progress::new(0.5)` |
| `Spinner` | Loading indicator | `Spinner::new()` |
| `List` | Scrollable list | `List::new(items)` |
| `Table` | Data table | `Table::new(vec![Column::new("Name")]).row(vec!["Ada"])` |

### Layout Widgets

| Widget | Description | Example |
|--------|-------------|---------|
| `vstack()` | Vertical layout | `vstack().child(a).child(b)` |
| `hstack()` | Horizontal layout | `hstack().gap(2).child(a).child(b)` |
| `Border` | Add border | `Border::rounded().child(content)` |
| `ScrollView` | Scrollable area; you render the content into its buffer | `ScrollView::new().content_height(100)` |
| `Tabs` | Tab bar; you render the selected tab's content | `Tabs::new().tab("A").tab("B")` |

### Key Events

```rust
match event.key {
    Key::Char('q') => { /* q pressed */ }
    Key::Enter => { /* enter pressed */ }
    Key::Up | Key::Char('k') => { /* up navigation */ }
    Key::Down | Key::Char('j') => { /* down navigation */ }
    Key::Escape => { /* escape pressed */ }
    _ => {}
}
```
