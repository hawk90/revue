<div align="center">

<img src="assets/banner.svg" alt="Revue" width="480">

**/rɪˈvjuː/** — *Re + Vue* — A Vue-style TUI framework for Rust

[![crates.io](https://img.shields.io/crates/v/revue?style=for-the-badge&logo=rust&logoColor=white&color=orange)](https://crates.io/crates/revue)
[![docs.rs](https://img.shields.io/docsrs/revue?style=for-the-badge&logo=docs.rs&logoColor=white)](https://docs.rs/revue)
[![GitHub Stars](https://img.shields.io/github/stars/hawk90/revue?style=for-the-badge&logo=github)](https://github.com/hawk90/revue/stargazers)

[![CI](https://img.shields.io/github/actions/workflow/status/hawk90/revue/ci.yml?style=flat-square&label=CI)](https://github.com/hawk90/revue/actions/workflows/ci.yml)
[![codecov](https://img.shields.io/codecov/c/github/hawk90/revue?style=flat-square&logo=codecov&logoColor=white)](https://codecov.io/gh/hawk90/revue)
[![license](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
[![Rust 1.95+](https://img.shields.io/badge/MSRV-1.95%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![downloads](https://img.shields.io/crates/d/revue?style=flat-square&label=downloads&color=blue)](https://crates.io/crates/revue)

[Quick Start](#quick-start) · [Tutorials](docs/tutorials/) · [Examples](examples/) · [Documentation](docs/) · [Contributing](CONTRIBUTING.md)

</div>

<br>

## Why Revue?

> Build terminal UIs like you build web apps — with **CSS** and **reactive state**.

- **CSS Styling** — Write styles in familiar CSS syntax with variables, selectors, and pseudo-classes
- **Reactive State** — Vue-inspired `Signal`/`Computed`/`Effect` system: derived values and side effects follow your state
- **100+ Widgets** — Rich component library: inputs, tables, charts, markdown, and more
- **Hot Reload** — See CSS changes instantly without restarting your app (`hot-reload` feature)
- **Developer Tools** — Widget inspector, snapshot testing, and performance profiler built-in
- **Single Binary** — Pure Rust, no runtime dependencies, blazing fast

<br>

## Quick Start

```bash
cargo add revue
```

```rust
use revue::prelude::*;

fn main() -> Result<()> {
    let mut app = App::builder()
        .style("styles.css")
        .build();

    let counter = Counter::new();
    app.run(counter, |event, counter, app| match event {
        Event::Key(key) if key.key == Key::Char('q') => {
            app.quit();
            false
        }
        Event::Key(key) => counter.handle_key(&key.key),
        _ => false,
    })
}

struct Counter {
    count: Signal<i32>,
}

impl Counter {
    fn new() -> Self {
        Self { count: signal(0) }
    }

    fn handle_key(&mut self, key: &Key) -> bool {
        match key {
            Key::Up => { self.count.update(|n| *n += 1); true }
            Key::Down => { self.count.update(|n| *n -= 1); true }
            _ => false,
        }
    }
}

impl View for Counter {
    fn render(&self, ctx: &mut RenderContext) {
        let count = self.count.get();
        vstack()
            .child(Text::new(format!("Count: {}", count)).bold().class("count"))
            .child(Text::new("↑/↓ to change, q to quit").class("hint"))
            .render(ctx);
    }
}
```

```css
/* styles.css */
:root {
    --primary: cyan;
}

.count {
    color: var(--primary);
}

.hint {
    color: gray;
    margin-top: 1;
}
```

<br>

## Key Features

### Reactive Forms

Automatic validation with type-safe form state:

```rust
use revue::patterns::form::FormState;

let form = FormState::new()
    .field("email", |f| f
        .label("Email")
        .email()
        .required())
    .field("password", |f| f
        .label("Password")
        .password()
        .min_length(8))
    .field("confirm", |f| f
        .label("Confirm Password")
        .password()
        .matches("password"))
    .build();

// Reactive validation - errors auto-update when values change
form.set_value("email", "invalid");
assert!(!form.is_valid());

form.set_value("email", "user@example.com");
// Validation automatically recalculates
```

See [Forms Tutorial](docs/tutorials/06-forms.md) for complete guide.

### Animation System

Rich animations with easing functions and keyframes:

```rust
use revue::prelude::*;
use revue::style::{easing, Animations};
use std::time::Duration;

// Interpolate a value over time with an easing function
let tween = Tween::new(0.0, 100.0, Duration::from_millis(300))
    .easing(easing::ease_out_cubic);

// Built-in presets
let fade = Animations::fade_in(Duration::from_millis(300));
let slide = Animations::slide_in_left(20.0, Duration::from_millis(500));
```

Keyframe and spring animations are also available — see the [`animations` example](examples/animations.rs).

### Worker Pool

Execute background tasks without blocking the UI:

```rust
use revue::worker::{WorkerHandle, WorkerPool};

// Spawn blocking task
let mut handle = WorkerHandle::spawn_blocking(|| {
    heavy_computation()
});

// Use worker pool
let pool = WorkerPool::new(4);
pool.submit(|| {
    fetch_data_from_api()
});
// Dropping the pool does not wait for its tasks; `pool.join_timeout(..)` does.

// Get result when ready (non-blocking)
if let Some(result) = handle.try_join() {
    // Update UI with result
}
```

### Hot Reload

CSS changes update instantly without restart. This needs the `hot-reload` feature
(`cargo add revue --features hot-reload`):

```rust
let mut app = App::builder()
    .style("styles.css")
    .hot_reload(true)  // Enable hot reload
    .build();

app.run(view, handler)?;
```

Edit `styles.css` and see changes immediately - no restart needed!

### DevTools

Widget inspector, state debugger, style inspector, event logger and profiler
panels in `revue::devtools::DevTools`. The app mounts the panel itself: revue
does not draw it over the view or bind a key to it. `.devtools(true)` sets a
flag the app reads with `app.is_devtools_enabled()` to decide whether to offer it.

```rust
let mut app = App::builder()
    .devtools(true)  // Read back with app.is_devtools_enabled()
    .build();

app.run(view, handler)?;
```

See the `revue::devtools` module docs for toggling and drawing the panel.

<br>

## Widgets

| Category | Components |
|:---------|:-----------|
| **Layout** | `vstack` `hstack` `grid` `scroll_view` `tabs` `accordion` `splitter` `layers` |
| **Input** | `input` `textarea` `select` `checkbox` `radio_group` `switch` `slider` `number_input` |
| **Forms** | `form` `form_field` — Built-in validation system |
| **Display** | `text` `markdown` `table` `tree` `list` `progress` `badge` `Image` `presentation` |
| **Feedback** | `modal` `toast` `notification_center` `tooltip` `popover` `alert` `callout` |
| **Charts** | `barchart` `line_chart` `sparkline` `heatmap` `gauge` `boxplot` `histogram` |
| **Advanced** | `rich_text_editor` `json_viewer` `csv_viewer` `diagram` `command_palette` |
| **Dev** | `DebugOverlay`, the `revue::devtools` panels, snapshot tests in `revue::testing` |

> **100+ Widgets** — See the [feature registry](docs/specs/features.yaml) for the complete list and status ([overview](docs/FEATURES.md))

<br>

## Starter Templates

`revue new` starts a project from a template:

| Template | Description |
|----------|-------------|
| `basic` | Counter: a `Signal`, key handling and a stylesheet |
| `dashboard` | Gauges, a sparkline and badges, updated on `Event::Tick` |
| `todo` | An input box, checkboxes and filters |
| `chat` | A user list with status avatars and a message input |

```bash
cargo install --git https://github.com/hawk90/revue revue-cli
revue new my-app --template dashboard && cd my-app && cargo run
```

The templates live in [revue-cli/templates](revue-cli/templates/); see the
[CLI guide](docs/guides/cli.md#revue-new) for what `revue new` writes.

<br>

## Examples

```bash
# Basics
cargo run --example counter       # Reactive counter with Signal
cargo run --example css_features  # CSS features showcase
cargo run --example todo          # Full-featured todo app
cargo run --example hello_world   # Minimal "Hello World"

# UI Components
cargo run --example form_validation  # Form validation demo
cargo run --example dashboard     # Charts and data widgets
cargo run --example gallery       # Widget showcase

# Advanced
cargo run --example animations    # Animation system
cargo run --example worker_basic  # Background tasks
cargo run --example slideshow --features markdown  # Terminal presentations
cargo run --example ide           # IDE layout: explorer, editor tabs, terminal

# Real-world
cargo run --example chat          # Messaging interface
cargo run --example data_explorer # Data grid with filtering and sorting
```

Browse all examples in the [examples/](examples/) directory.

<br>

## Tutorials

| Tutorial | Description | Time |
|:---------|:------------|:-----|
| [Getting Started](docs/tutorials/01-getting-started.md) | Install and create your first app | 5 min |
| [Counter App](docs/tutorials/02-counter.md) | Learn state management with signals | 10 min |
| [Todo App](docs/tutorials/03-todo.md) | Build a full-featured todo list | 20 min |
| [Reactive State](docs/tutorials/04-reactive.md) | Deep dive into Signal, Computed, Effect | 15 min |
| [Forms](docs/tutorials/06-forms.md) | Form handling with validation | 20 min |

<br>

## Guides

| Guide | Description |
|:------|:------------|
| [App Builder](docs/guides/app-builder.md) | Complete App Builder API reference |
| [Styling](docs/guides/styling.md) | CSS properties, selectors, and theming |
| [Layout](docs/guides/layout.md) | How stacks size children; `measure` and `fills` for custom widgets |
| [State Management](docs/guides/state.md) | Reactive state with signals |
| [Forms](docs/guides/forms.md) | Multi-step forms, dynamic fields, conditional validation, large forms |
| [Testing](docs/guides/testing.md) | Test your TUI apps |
| [Accessibility](docs/guides/accessibility.md) | Build inclusive apps |
| [Performance](docs/guides/performance.md) | Optimization tips |
| [Plugin System](docs/guides/plugins.md) | Create and use plugins |
| [Animations](docs/guides/animations.md) | Tween and keyframe animations |
| [Drag & Drop](docs/guides/drag-drop.md) | Drag and drop system |
| [Routing](docs/guides/routing.md) | Navigation and routing |
| [Store](docs/guides/store.md) | Centralized state management |
| [Query](docs/guides/query.md) | Query DSL for filtering, sorting and searching items |
| [Error Handling](docs/guides/error-handling.md) | Errors, panics and terminal restoration |
| [CLI](docs/guides/cli.md) | The `revue` command: new projects, templates, dev server |
| [Constructor Patterns](docs/guides/constructor-patterns.md) | Widget construction patterns |
| [Feature Flags](docs/guides/feature-flags.md) | Cargo feature configuration |

<br>

## Comparison

<!-- comparison-table-start -->
| | Revue | ratatui | reratui | Cursive | Textual |
|:--|:--:|:--:|:--:|:--:|:--:|
| **Type** | Framework | Library | Framework | Framework | Framework |
| **Language** | Rust | Rust | Rust | Rust | Python |
| **Architecture** | Retained | Immediate | Immediate (on ratatui) | Retained | Retained |
| **Styling** | CSS Files | Inline | Inline-style | Theme | CSS (.tcss) |
| **State** | Signals | Manual | Hooks | Callback | Reactive |
| **Widgets** | 100+ | ~15 built-in | wraps ratatui | ~40 | ~35 |
| **Layout** | Flex+Grid | Constraint | Constraint | Linear/Fixed | Flex+Grid |
| **Forms** | ✅ Built-in | ❌ | ❌ | Partial | ✅ |
| **Animation** | ✅ Tween+Keyframes | ❌ | ❌ | ❌ | ✅ |
| **Worker Pool** | ✅ | ❌ | ❌ | ❌ | ✅ |
| **Hot Reload** | ✅ | ❌ | ❌ | ❌ | ✅ |
| **Devtools** | ✅ | ❌ | ❌ | ❌ | ✅ |
| **Single Binary** | ✅ | ✅ | ✅ | ✅ | ❌ |
<!-- comparison-table-end -->
<!-- Last verified: 2026-07-04 -->

> **Note**: [ratatui](https://crates.io/crates/ratatui) is a low-level TUI *library* (like React's DOM), not a framework — the higher-level layer is fragmented across several Rust projects, of which [r3bl_tui](https://crates.io/crates/r3bl_tui), [tui-realm](https://crates.io/crates/tuirealm), and [iocraft](https://crates.io/crates/iocraft) are the most active today. See the [Framework Comparison](docs/FRAMEWORK_COMPARISON.md) for a detailed, verified breakdown.

<br>

## Documentation

- **[Getting Started](docs/tutorials/01-getting-started.md)** — 5-minute tutorial
- **[Features](docs/FEATURES.md)** — Overview and design notes; full list and status in [docs/specs/features.yaml](docs/specs/features.yaml)
- **[App Builder Guide](docs/guides/app-builder.md)** — Complete App Builder API reference
- **[Styling Guide](docs/guides/styling.md)** — CSS properties and theming
- **[State Management](docs/guides/state.md)** — Signals, Computed, Effects
- **[Migrating to 3.0](docs/migration/v3.0.0.md)** — What changes coming from 2.x
- **[API Reference](https://docs.rs/revue)** — Full API documentation
- **[Architecture](docs/ARCHITECTURE.md)** — System design

<br>

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

```bash
git clone https://github.com/hawk90/revue.git
cd revue && cargo test
```

**Development workflow:**
1. Fork the repository
2. Create a feature branch (`feat/your-feature`, `fix/your-bug`)
3. Make your changes with tests
4. Run the checks in [CONTRIBUTING.md](CONTRIBUTING.md)
5. Submit a pull request

<br>

## License

MIT License — see [LICENSE](LICENSE) for details.

<div align="center">
<br>

**[↑ Back to Top](#why-revue)**

[crates.io](https://crates.io/crates/revue) · [docs.rs](https://docs.rs/revue) · [GitHub](https://github.com/hawk90/revue)

<sub>Built with Rust</sub>

</div>
