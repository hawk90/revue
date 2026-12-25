# App Builder Guide

The App Builder is the entry point for all Revue applications. It provides a fluent API for configuring your app with plugins, styles, hot reload, and developer tools.

## Overview

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder()
        .plugin(MyPlugin::new())
        .style("styles.css")
        .hot_reload(true)  // needs the `hot-reload` feature
        .devtools(true)
        .build();

    app.run(MyView, handler)?;
    Ok(())
}
```

## Builder Methods

### new()

Creates a new AppBuilder with default settings.

```rust
let builder = App::builder();
```

**Default values:**
- `hot_reload`: `false`
- `devtools`: `true` (when `devtools` feature is enabled)
- `mouse_capture`: `true`
- `dom_from_render`: `true`
- `css_layout`: `true`
- `incremental_dom`: `false`
- `tab_navigation`: `false`

### plugin(P)

Registers a plugin to extend application functionality.

```rust
use revue::plugin::{LoggerPlugin, PerformancePlugin};

App::builder()
    .plugin(LoggerPlugin::new().verbose(true))
    .plugin(PerformancePlugin::new())
```

See [Plugin System Guide](./plugins.md) for details on creating and using plugins.

### style(path)

Loads CSS styles from a file.

```rust
App::builder()
    .style("styles.css")
    .style("theme/dark.css")
```

Multiple `.style()` calls merge the stylesheets together.

### css(css_string)

Adds inline CSS styles directly.

```rust
App::builder()
    .css(r#"
        .container {
            margin: 1;
            border: rounded cyan;
        }
    "#)
```

Useful for quick prototyping or small apps.

### hot_reload(enabled)

Enables automatic CSS reloading when files change.

```rust
App::builder()
    .style("styles.css")
    .hot_reload(true)
```

**How it works:**
- Watches the directories of the CSS files added via `.style()` (so editors
  that save by renaming a temp file over the original are seen too)
- On a change, rebuilds the whole stylesheet from its sources in the order
  they were added: edited, added *and deleted* declarations take effect
- A file that does not parse keeps its last good version and logs a warning
- No application restart required

**Requirements:**
- The `hot-reload` cargo feature (not on by default; without it this is a
  no-op, so release builds carry no file watcher)
- At least one CSS file must be specified via `.style()`; inline `.css()` is
  not watched

**`REVUE_HOT_RELOAD`:** with the feature compiled in, setting this environment
variable (to anything but empty, `0`, `false`, `no` or `off`) turns hot reload
on even without `.hot_reload(true)`. [`revue dev`](cli.md#revue-dev) uses it:
it builds with `--features revue/hot-reload` and runs the app with
`REVUE_HOT_RELOAD=1`, so a generated project reloads CSS without code
changes.

### devtools(enabled)

Sets the devtools flag, which the app reads with `app.is_devtools_enabled()`.

```rust
App::builder()
    .devtools(true)   // app.is_devtools_enabled() returns true
```

The flag is for the app to read: revue does not draw the devtools panel or
bind a key to it. The panel (`revue::devtools::DevTools`: widget inspector,
state debugger, style inspector, event logger, profiler) is mounted by the app,
which picks the key that toggles it and renders it over the view; see the
`revue::devtools` module docs. The `devtools` cargo feature turns the flag on
by default.

### mouse_capture(enabled)

Controls whether the app captures mouse events.

```rust
App::builder()
    .mouse_capture(false)  // Disable mouse handling
```

**When to disable:**
- Running in environments without mouse support
- Passing mouse events through to terminal
- Debugging keyboard-only workflows

**Default:** `true`

### incremental_dom(enabled)

Reconciles the DOM against the view on every frame.

```rust
App::builder()
    .incremental_dom(true)
```

**Default:** `false`. With it off the DOM is built once, on the first frame, and
then stops following the view — a widget added later is invisible to CSS
matching, layout and devtools until something forces a rebuild.

With it on, nodes that still match keep their `DomId`, their state (focus,
hover, selection) and their cached style. Widgets in a dynamic collection should
implement [`View::key`](https://docs.rs/revue/latest/revue/widget/trait.View.html#method.key)
so they are matched by identity rather than by position — see
[Performance › Incremental DOM](performance.md#incremental-dom-reconciliation).

It only matters with [`dom_from_render`](#dom_from_renderenabled) turned off:
the default render-built DOM reconciles every frame on its own.

### dom_from_render(enabled)

Builds the DOM from the render traversal instead of `View::children`.

```rust
App::builder()
    .dom_from_render(false)  // 2.x behavior
```

**Default:** `true` (since 3.0). The frame renders twice, every widget rendered
through `RenderContext::render_child` gets a node and its own computed style,
and CSS works throughout the tree. Implies per-frame reconciliation.

Turned off, the DOM only contains widgets exposed through `View::children`,
which almost nothing implements — so a real application has a DOM of one node
and CSS never reaches a widget below the root. That was the 2.x default.

Only children routed through `RenderContext::render_child` get a node. A widget
a view paints straight into its own `ctx` — `Text::new("hi").render(ctx)` rather
than `vstack().child(Text::new("hi"))` — *is* that view's own node rather than a
child of it, so it carries the parent's id and classes and no rule written for
it can select it. This catches people out; if a selector matches nothing, check
that the widget is a `render_child` away from its parent.

It is also what makes the mouse able to find anything: the paint pass records
where each node landed, the event loop asks that record what is under the
pointer, `:hover` moves there, and a left click focuses the nearest enclosing
focusable widget. Only a left button press moves focus. A click on something
that cannot take focus, such as a label or a plain container, leaves focus
where it was, so clicking a label does not take focus away from the field
being typed in. Without it neither `:hover` nor `:focus` matches anything,
which is what a running application did in 2.x — see
[Phase 2 Hit Test](https://github.com/hawk90/revue/blob/8f9dcb2e850e85e04f252a388e52ed037fe57179/docs/refactor/phase2-hit-test.md).

Costs 1.5–2.8x per frame. See
[Performance › DOM from the render traversal](performance.md#dom-from-the-render-traversal).

### tab_navigation(enabled)

Lets Tab and Shift+Tab move `:focus` between focusable widgets.

```rust
App::builder()
    .tab_navigation(true)
```

**Default:** `false`. Until this existed the only thing that produced focus in a
running application was a click, so an application driven from the keyboard had
no `:focus` at all and every rule naming it was dead.

Tab walks the DOM in **document order** — the order the reader meets things,
not the order widgets were registered — skipping `disabled` nodes and wrapping
at both ends. A widget that moves in the view moves in the tab ring with it.
Shift+Tab goes backwards; both the `BackTab` key most terminals send and `Tab`
with a shift flag are read that way.

It is off by default because Tab is a key an existing application may already
handle itself, and the runtime taking it would be a silent behavior change. The
application's own handler runs first either way, and can keep a Tab for itself
with `app.prevent_default()` (see [Default actions](#default-actions-and-prevent_default)).

This sets `NodeState.focused` and nothing else. Widgets still read their own
`focused` field, so no widget *behavior* changes — what changes is that
`:focus` rules match without a mouse.

### css_layout(enabled)

Lets CSS box properties override the geometry a container computed.

```rust
App::builder()
    .css_layout(false)  // keep CSS colors, ignore CSS box properties
```

**Default:** `true` (since 3.0), and inert without `dom_from_render` — the
properties are read from the node the paint pass is holding, and without the
render traversal there is no such node below the root.

Container widgets keep deciding the *flow*: `vstack()` still stacks, and its
`gap` and per-child sizes still apply. On top of that, a node's own specified
`display`, `width`, `height`, `margin` and `min-*`/`max-*` adjust the box the
container handed it — which is what makes `#sidebar { width: 20; }` and
`.hidden { display: none; }` do something.

`gap` — and `column-gap` / `row-gap` — reaches `vstack`, `hstack` and `grid`
too. It describes flow, so the container reads it rather than having it applied
from outside. All three track whether the stylesheet specified them, so
`gap: 0` closes a gap the builder opened rather than reading as "said nothing".

Not applied: `padding`, which insets a widget's content and would move the
border of a widget that draws one; and `flex-*` (other than `flex-wrap`) /
`grid-template-*`, which the container computes itself. 4.0 moves them onto one layout engine
([#1144](https://github.com/hawk90/revue/issues/1144)).

### size(width, height)

Sets the initial size instead of asking the terminal. Tests, snapshots and CI need
it, because there the terminal size is missing or not fixed.

```rust
App::builder()
    .size(80, 24)
```

### build()

Constructs the `App` instance with all configured settings.

```rust
let mut app = App::builder()
    .style("styles.css")
    .hot_reload(true)
    .build();
```

**What happens during `build()`:**
1. Collects and merges all CSS stylesheets
2. Merges plugin-provided styles
3. Initializes all plugins
4. Sets up hot reload watcher (if enabled)
5. Creates the app instance

## App Instance Methods

After calling `.build()`, you get an `App` instance with two run methods. Use `run()` when you need full event access (mouse, resize, etc.) or a key that quits the app, and `run_with_handler()` for keyboard-only apps that quit with Ctrl+C.

### run<V, H>(view, handler)

Starts the event loop with full event handling. The handler receives all events (key, mouse, resize) and has access to the app instance.

```rust
app.run(MyView, |event, view, app| {
    match event {
        Event::Key(key) => match key.key {
            Key::Char('q') => {
                app.quit(); // stop the event loop
                false
            }
            Key::Up => {
                view.move_up();
                true // redraw
            }
            _ => false,
        },
        _ => false,
    }
});
```

**Parameters:**
- `view`: Your view implementation (implements `View` trait)
- `handler`: Event handler closure. It returns `bool`: `true` asks for a redraw. The return value never quits the app; call `app.quit()` for that.

**Returns:** `Result<()>`

### Default actions and `prevent_default()`

After the handler returns, revue acts on some keys itself:

- **Ctrl+C** quits the app.
- **Tab / Shift+Tab** move `:focus`, when [`tab_navigation`](#tab_navigationenabled) is on.

To keep one of these keys for the app, call `app.prevent_default()` from the handler. It applies to the current event only, like `preventDefault()` in the DOM:

```rust
app.run(view, |event, view, app| match event {
    // First Ctrl+C cancels the running task; the next one quits
    Event::Key(k) if k.is_ctrl_c() && view.task_running() => {
        view.cancel_task();
        app.prevent_default();
        true
    }
    // A key the focused input used is not acted on again
    Event::Key(k) => {
        let used = view.input.handle_key_event(k);
        if used {
            app.prevent_default();
        }
        used
    }
    _ => false,
})
```

`Input` uses Ctrl+C only to copy a selection. Without a selection it leaves the key alone, and Ctrl+C quits as usual.

Signals are separate. In raw mode Ctrl+C is a key, not `SIGINT`. `SIGTERM`, `SIGHUP` and an external `SIGINT` always shut the app down cleanly (see [Error Handling](error-handling.md#termination-signals)).

### run_with_handler<V, H>(view, handler)

Simplified version for keyboard-only apps. The handler receives only key events and the view — no app instance or mouse/resize events. It returns whether to redraw. With no `app`, the handler cannot quit the app: returning `false` only skips the redraw, and only Ctrl+C (or a termination signal) ends it. It cannot call `prevent_default()` either. Use `run()` with `app.quit()` for a quit key such as `q`.

```rust
app.run_with_handler(MyView, |key, view| view.handle_key(&key.key));
```

### run_on<V, H, W, S>(view, terminal, events, handler)

Runs on a terminal and an event source the caller owns, such as one session of a program that serves many over SSH. It touches nothing process-wide: no raw mode, no panic hook, no signal handlers, and it does not restore the terminal at the end.

`events` is anything that implements `EventSource`; a channel `Receiver<Event>` does. The size comes from `terminal`, and an `Event::Resize` from `events` changes it. The bytes go to the terminal's writer, which you drain or bound. The loop ends when the app quits or `events` closes.

```rust
let (input, events) = std::sync::mpsc::channel();
let mut terminal = Terminal::with_size(session_writer, 80, 24);
app.run_on(MyView, &mut terminal, events, |event, view, app| view.handle(event));
```

`Event::Tick` arrives about once per frame in every run method, whatever the input.

## Common Patterns

### Minimal App

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder().build();
    app.run(HelloWorld, |event, _, app| {
        if matches!(event, Event::Key(k) if k.key == Key::Char('q')) {
            app.quit();
        }
        false
    })
}
```

### Production App with All Features

```rust
use revue::prelude::*;
use revue::plugin::{LoggerPlugin, PerformancePlugin};

fn main() -> Result<()> {
    let mut app = App::builder()
        // Styling
        .style("styles/theme.css")
        .css(".inline-style { color: cyan; }")
        .hot_reload(true)

        // Development
        .devtools(true)

        // Plugins
        .plugin(LoggerPlugin::new().verbose(true))
        .plugin(PerformancePlugin::new())

        // Input
        .mouse_capture(true)

        .build();

    app.run(MyApp, event_handler)?;
    Ok(())
}
```

### Plugin-Only App

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder()
        .plugin(MyPlugin::new())
        .build();

    app.run(MyView, handler)?;
    Ok(())
}
```

### CSS-Only Styling

```rust
let mut app = App::builder()
    .style("base.css")
    .style("components.css")
    .style("theme.css")
    .build();
```

### Inline CSS for Prototyping

```rust
let mut app = App::builder()
    .css(r#"
        .header { background: blue; color: white; }
        .content { margin: 1; }
        Button { background: var(--primary); }
        :root { --primary: #bd93f9; }
    "#)
    .build();
```

## Configuration Examples

### Development Mode

```rust
#[cfg(debug_assertions)]
let app = App::builder()
    .hot_reload(true)
    .devtools(true)
    .plugin(LoggerPlugin::new())
    .build();

#[cfg(not(debug_assertions))]
let app = App::builder()
    .hot_reload(false)
    .devtools(false)
    .build();
```

### Feature Flags

```toml
# Cargo.toml
[dependencies]
revue = { version = "3", features = ["devtools", "hot-reload"] }
```

### Conditional Hot Reload

```rust
let mut builder = App::builder()
    .style("styles.css");

// Only enable hot reload in debug builds
#[cfg(debug_assertions)]
{
    builder = builder.hot_reload(true);
}

let mut app = builder.build();
```

## Best Practices

### 1. Use `.style()` for Production

```rust
// Good for production
App::builder().style("styles.css")

// Avoid inline CSS in production
App::builder().css(".inline { ... }")
```

### 2. Enable Hot Reload in Development

```rust
#[cfg(debug_assertions)]
let builder = App::builder()
    .style("styles.css")
    .hot_reload(true);

#[cfg(not(debug_assertions))]
let builder = App::builder()
    .style("styles.css")
    .hot_reload(false);
```

### 3. Order Matters

Style methods can be called in any order, but a common pattern is:

```rust
App::builder()
    // 1. Plugins first
    .plugin(LoggerPlugin::new())
    .plugin(MyPlugin::new())

    // 2. Styles
    .style("base.css")
    .style("theme.css")
    .css(".overrides { }")

    // 3. Features
    .hot_reload(true)
    .devtools(true)
    .mouse_capture(true)

    // 4. Build
    .build()
```

### 4. Propagate Run Errors

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder()
        .style("styles.css")
        .build();

    app.run(MyView, handler)?;
    Ok(())
}
```

`run()` returns an error when the terminal fails. `build()` returns the `App` itself, not a `Result`: a problem with a stylesheet or a plugin is only logged (see below).

## Error Handling

These warnings go to the `tracing` crate, so they are only visible with the
`tracing` feature and a subscriber installed by the app.

### Missing CSS Files

```rust
// Missing files log a warning but don't crash
let app = App::builder()
    .style("missing.css")  // Logs warning, continues
    .build();
```

### Invalid CSS

```rust
// Invalid CSS logs a warning but doesn't crash
let app = App::builder()
    .css("not valid {{{ css")  // Logs warning, continues
    .build();
```

### Plugin Initialization Failures

```rust
// Plugin failures log a warning but don't prevent startup
let app = App::builder()
    .plugin(FailingPlugin::new())  // Logs warning, continues
    .build();
```

## Feature Flags

| Feature | Default | Description |
|---------|:-------:|-------------|
| `devtools` | No | Turn the devtools flag on by default |
| `hot-reload` | No | Enable CSS hot reload |

```toml
# Enable all features
revue = { version = "3", features = ["full"] }

# Minimal (not even the default `async` and `config`)
revue = { version = "3", default-features = false }

# Selective
revue = { version = "3", features = ["devtools"] }
```

## See Also

- [Getting Started Tutorial](../tutorials/01-getting-started.md)
- [Plugin System Guide](./plugins.md)
- [Styling Guide](./styling.md)
- [devtools(enabled)](#devtoolsenabled)
