# Architecture

## Overview

Revue is a layered TUI framework inspired by web technologies (Vue.js, CSS) but built for terminal environments with Rust's performance.

```
┌─────────────────────────────────────────────────────────────────┐
│                        Application                               │
│                    (User's App Code)                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │   Widget    │  │   Style     │  │  Reactive   │              │
│  │   Layer     │  │   Layer     │  │   Layer     │              │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘              │
│         │                │                │                      │
│         └────────────────┼────────────────┘                      │
│                          │                                       │
│                   ┌──────▼──────┐                                │
│                   │   Layout    │                                │
│                   │   Layer     │                                │
│                   └──────┬──────┘                                │
│                          │                                       │
│         ┌────────────────┼────────────────┐                      │
│         │                │                │                      │
│  ┌──────▼──────┐  ┌──────▼──────┐  ┌──────▼──────┐              │
│  │    Text     │  │   Render    │  │   Event     │              │
│  │   Layer     │  │   Layer     │  │   Layer     │              │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘              │
│         │                │                │                      │
│         └────────────────┼────────────────┘                      │
│                          │                                       │
│                   ┌──────▼──────┐                                │
│                   │  Terminal   │                                │
│                   │ (crossterm) │                                │
│                   └─────────────┘                                │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

## Layer Descriptions

### 1. Widget Layer (`src/widget/`)

Provides the building blocks for UI construction. Contains 100+ widgets grouped into category modules under `src/widget/`. The tree below is representative, not exhaustive — each category holds more widgets than shown.

```
src/widget/
├── mod.rs
├── traits/                # View, Widget traits
├── macros.rs              # Widget builder macros
│
├── layout/                # Containers & structure
│   ├── stack/             #   VStack, HStack
│   ├── grid/              #   Grid layout
│   ├── card/              #   Card container
│   ├── border/            #   Border decoration
│   ├── scroll.rs          #   Scrollable container
│   ├── splitter/          #   Split panes
│   ├── tabs/              #   Tab container
│   ├── accordion/         #   Accordion
│   ├── sidebar/           #   Sidebar
│   ├── layer.rs           #   Layers: children drawn on top of each other
│   └── collapsible/       #   Collapsible sections
│
├── input/                 # Interactive input widgets
│   └── input_widgets/
│       ├── input/         #   Text input
│       ├── textarea/      #   Multi-line editor
│       ├── button.rs      #   Button
│       ├── checkbox/      #   Checkbox
│       ├── radio/         #   Radio buttons
│       ├── switch/        #   Toggle switch
│       ├── select/        #   Dropdown select
│       ├── slider/        #   Slider control
│       ├── color_picker/  #   Color picker
│       ├── autocomplete/  #   Autocomplete input
│       └── stepper/       #   Step indicator
│
├── data/                  # Data display & visualization
│   ├── list.rs            #   List widget
│   ├── virtuallist/       #   Virtualized list
│   ├── table.rs           #   Data table
│   ├── tree/              #   Tree view
│   ├── filetree/          #   File tree
│   ├── datagrid/          #   Data grid
│   ├── calendar/          #   Calendar
│   ├── timeline/          #   Timeline
│   └── chart/             #   Charts
│       ├── barchart/      #     Bar chart
│       ├── piechart/      #     Pie/donut chart
│       ├── scatterchart/  #     Scatter/bubble chart
│       ├── histogram/     #     Histogram
│       ├── boxplot/       #     Box-and-whisker plot
│       ├── candlechart/   #     Candlestick chart
│       ├── heatmap/       #     Heat map
│       ├── sparkline.rs   #     Sparkline
│       └── timeseries/    #     Time series
│
├── display/               # Static/decorative display
│   ├── text/              #   Text display
│   ├── richtext/          #   Styled text
│   ├── bigtext.rs         #   Large ASCII text
│   ├── digits/            #   Large digit display
│   ├── badge.rs           #   Badge
│   ├── tag.rs             #   Tag/chip
│   ├── avatar/            #   Avatar
│   ├── progress.rs        #   Progress bar
│   ├── spinner.rs         #   Loading spinner
│   ├── skeleton/          #   Skeleton loader
│   ├── gauge/             #   Gauge/meter
│   └── divider.rs         #   Divider
│
├── feedback/              # Overlays & notifications
│   ├── modal/             #   Modal dialog
│   ├── toast/             #   Toast notifications
│   ├── notification/      #   Notification center
│   ├── alert/             #   Alert box
│   ├── tooltip/           #   Tooltip
│   ├── popover/           #   Popover
│   ├── menu/              #   Menu
│   └── statusbar/         #   Status bar
│
├── developer/             # Developer-facing widgets
│   ├── terminal/          #   Embedded terminal
│   ├── code_editor/       #   Code editor
│   ├── httpclient/        #   HTTP client widget
│   ├── aistream/          #   AI streaming widget
│   ├── diff/              #   Diff viewer
│   ├── procmon/           #   Process monitor
│   ├── vim/               #   Vim mode
│   └── tree_sitter_highlight/ #   Syntax highlighting (tree-sitter)
│
├── markdown/              # Markdown renderer (events, blocks, parser, types, helpers)
│
└── # Additional top-level widgets & categories
    ├── callout/           # Callout/admonition
    ├── syntax/            # Syntax highlighting support
    ├── mermaid/           # Mermaid diagrams
    ├── canvas/            # Drawing canvas
    ├── command_palette/   # Ctrl+P command palette
    ├── breadcrumb/        # Breadcrumb
    ├── datetime_picker/   # Date/time picker
    ├── range_picker/      # Range selection
    ├── multi_select/      # Multi-select
    ├── filepicker/        # File picker dialog
    ├── dropzone/          # Drag-and-drop zone
    ├── sortable/          # Sortable list
    ├── form/              # Form, form_field(), masked input, rich text editor
    ├── qrcode/            # QR code
    ├── image/             # Image: paints a placeholder; `kitty_escape()` encodes the picture (#2031)
    ├── link.rs            # Clickable links
    ├── pagination/        # Pagination
    ├── slides.rs          # Slide widget
    ├── theme_picker/      # Theme selector
    ├── zen.rs             # Zen mode
    └── debug_overlay/     # Debug overlay
```

**Key Traits:**

```rust
/// Core trait for all renderable components
pub trait View {
    fn render(&self, ctx: &mut RenderContext);
    // the other methods (id, classes, children, key, measure, ...) have defaults
}
```

### 2. Style Layer (`src/runtime/style/`)

CSS parsing, selector matching, and style computation. The CSS engine is a
custom, hand-written parser — Revue does **not** depend on `cssparser` or the
`selectors` crate.

```
src/runtime/style/
├── mod.rs
├── parser/          # Custom CSS parser (parse, values, var(), apply, @keyframes)
├── properties/      # CSS property definitions
├── computed.rs      # Computed style values
├── transition/      # CSS transitions (definitions, running state)
├── animation/       # Tween, KeyframeAnimation, Stagger, presets (driven from Rust)
├── theme/           # Theme struct, palettes, built-in themes, ThemeManager
├── theme_signal.rs  # The current theme as a Signal (use_theme, set_theme)
├── themes/          # BuiltinTheme stylesheets (.css)
└── error/           # ParseError and property suggestions
```

Selector matching lives alongside the DOM/cascade code in `src/runtime/dom/`
(`selector/`, `cascade/`).

**Style Resolution Flow:**

```
CSS File → Parse → Selector Match → Cascade → Compute → Apply
    │                    │              │         │
custom parser      dom selector    specificity  inheritance
```

**CSS the parser reads** (`src/runtime/style/parser/apply.rs`):

| Category | Properties |
|----------|------------|
| Layout | `display`, `position`, `flex-direction`, `flex-wrap`, `flex-grow`, `flex`, `justify-content`, `align-items`, `align-self`, `order`, `gap`, `column-gap`, `row-gap`, `grid-template-*`, `grid-row`, `grid-column` |
| Box | `padding`, `padding-*`, `margin`, `margin-*`, `width`, `height`, `min-*`, `max-*`, `top`, `right`, `bottom`, `left` |
| Border | `border` (shorthand), `border-style`, `border-color` |
| Colors | `color`, `background`, `background-color` — formats: hex, rgb/rgba, hsl/hsla, named colors, `transparent` |
| Text | `text-align`, `font-weight`, `text-decoration` |
| Visual | `opacity`, `visibility`, `overflow`, `z-index` |
| Variables | `:root { --name: value; }`, `var(--name)`, `var(--name, fallback)` |
| Animation | `transition`, `@keyframes`, `animation` |

Reading a property is not the same as acting on it. The
[Styling Guide](guides/styling.md#parsed-but-not-applied-yet-planned-for-3x)
lists the properties that nothing applies at paint time yet, and has the full
list of selectors and pseudo-classes.

### 3. Reactive Layer (`src/state/reactive/`)

Vue-inspired reactivity system.

```
src/state/reactive/
├── mod.rs
├── signal.rs        # Signal<T> - reactive state
├── signal_vec.rs    # SignalVec<T> - reactive collections
├── computed.rs      # Computed<T> - derived values
├── effect.rs        # Effect - side effects
├── context.rs       # Reactive context/scope management
├── batch.rs         # Batched updates
├── tracker.rs       # Dependency tracking (thread-local)
├── runtime.rs       # Reactivity runtime
├── cross_thread.rs  # Queue for changes made on other threads
├── incremental.rs   # Derived collections updated item by item
├── async_state.rs   # use_async and AsyncState
└── store/           # Stores and the store registry
```

**Core Types:**

- `Signal<T>` (`signal.rs`) holds its value in an `Arc<RwLock<T>>`, so a clone
  is a handle to the same value and can move to another thread. `get()` clones
  the value, `set()` and `update()` change it and notify the subscribers.
- `Computed<T>` (`computed.rs`) is lazy: a change to a dependency only marks it
  stale, and the next `get()` computes the value again and caches it.
- `Effect` (`effect.rs`) runs its closure once when it is created and again
  after a dependency changes. It stops when it is dropped.

Dependencies are not declared. While a `Computed` or an `Effect` runs,
`tracker.rs` records every signal it reads.

**Reactivity Flow:**

```
Signal::set() → Notify Subscribers
                      │
                      ├── Computed (marked stale, computed on the next get)
                      └── Effect (runs again)
```

A signal does **not** schedule a redraw. The event loop draws when the event
handler returns `true` (see [Event Loop](#8-app-layer-srccoreapp)). A signal set
on another thread reaches computed values and effects on the thread that created
them; the loop applies such changes once per pass.

### 4. Layout Layer (`src/runtime/layout/`)

Custom flexbox and grid layout engine. Revue implements its own layout solver —
it does **not** depend on `taffy`.

```
src/runtime/layout/
├── mod.rs
├── engine.rs        # Layout engine entry point
├── node.rs          # Layout node model
├── tree.rs          # Layout tree management
├── compute.rs       # Layout computation
├── flex.rs          # Flexbox algorithm
├── grid.rs          # Grid algorithm
├── block.rs         # Block layout
├── position.rs      # Absolute/relative positioning
├── anchored.rs      # Placing a popup next to an anchor
├── weights.rs       # Splitting a length by weight
└── responsive/      # Breakpoints, viewport and container queries
```

**Layout Process:**

```
LayoutEngine::create_node() → LayoutEngine::compute() → LayoutEngine::layout() → Rect
```

`App` does not run this engine today: nothing in the draw reads its result, so
`draw.rs` keeps it off. A container places its own children while it renders,
and a node's CSS box properties then adjust the area it was given
([`css_layout`](guides/performance.md#css-box-properties)). 4.0 moves both onto
one engine ([#1144](https://github.com/hawk90/revue/issues/1144)).

### 5. Text Layer (`src/text/`)

Unicode handling and text measurement.

```
src/text/
├── mod.rs
├── width.rs         # char_width, CharWidthTable (deprecated)
├── wrap.rs          # Text wrapping and truncation
└── bidi/            # Bidirectional text
```

**Width:** every cell is measured with `char_width` (`utils::unicode::char_width`, built on
unicode-width), so layout, wrapping and the buffer agree on one width per character. `CharWidthTable`
holds per-terminal CJK, emoji and Nerd Font widths, but rendering never read it; it is deprecated since
3.20.0, and 4.0 makes the width policy one setting (#1148).

### 6. Render Layer (`src/runtime/render/`)

Double buffering and terminal output.

```
src/runtime/render/
├── mod.rs
├── buffer.rs          # Buffer: a grid of cells
├── diff.rs            # Buffer diff algorithm
├── cell.rs            # Terminal cell representation
├── batch.rs           # RenderBatch: draw operations applied to a buffer together
├── image_protocol/    # Terminal image protocols (Kitty, iTerm2, Sixel)
├── backend/           # Rendering backends
└── terminal/          # Terminal driver
```

**Rendering Pipeline:**

```
View::render() → Buffer (new) → Diff (old vs new) → Changes → Terminal
                      │                │                │
                  write cells     find changes    crossterm
```

**Double Buffering:** `App` keeps two `Buffer`s. Each draw paints the whole view
into the cleared back buffer, and `diff()` compares it with the one on screen:

```rust
pub fn diff(old: &Buffer, new: &Buffer, dirty_rects: &[Rect]) -> Vec<Change>;
```

An empty `dirty_rects` compares every cell, which is what `App` does. The
terminal backend writes only the returned changes, then the buffers swap. A
`Cell` is one `char` with optional foreground and background colors, a
`Modifier`, and the ids of its hyperlink and escape sequence, if any.

### 7. Event Layer (`src/runtime/event/`)

Keyboard, mouse, paste and resize events.

```
src/runtime/event/
├── mod.rs
├── reader.rs        # Terminal event reader
├── source.rs        # Where the event loop gets its events (terminal or test)
├── handler.rs       # Event handler registry
├── custom/          # Custom events, bus and dispatcher
├── focus/           # FocusManager, focus traps, spatial navigation
├── keymap.rs        # Key binding system
├── click.rs         # Mouse click handling
├── drag/            # Drag and drop
├── gesture/         # Gesture recognition
└── ime/             # IME / composition input
```

**Event Flow:**

```
Terminal Input → EventReader → Event → your handler(&event, &mut view, &mut app)
                                              │
                                              └── default actions
```

Every event goes to the one handler given to `App::run`. There is no dispatch
to a focused widget and no bubbling: the handler calls `handle_key()` or
`handle_mouse()` on the widgets it owns. After the handler, the app runs its
default actions (Ctrl+C quits, Tab moves the focus when `tab_navigation` is on,
...), unless the handler called `app.prevent_default()`. See
[Default Actions](guides/app-builder.md#default-actions-and-prevent_default).

**Focus Management:** the app's own focus is the DOM node that `:focus` matches.
`FocusManager` (`focus/mod.rs`) is a separate helper that a view can own: it
keeps an ordered list of `WidgetId`s, with `next()`, `prev()`, `focus(id)`,
`move_focus(direction)` and focus traps.

### 8. App Layer (`src/core/app/`)

Application lifecycle and coordination.

```
src/core/app/
├── mod.rs                 # App struct, state flags, accessors
├── event_loop.rs          # run loop, event dispatch, hover/focus tracking
├── draw.rs                # draw pipeline: DOM, styles, buffers
├── signals.rs             # quit on SIGTERM, SIGHUP and SIGINT (unix)
├── style_sources.rs       # stylesheets in order: inline, files, plugins
├── builder.rs             # App builder pattern
├── router.rs              # Screen routing
├── declarative_router/    # Declarative routing
├── screen/                # Screen management
├── hot_reload/            # CSS hot reload (watcher, path checks)
├── inspector.rs           # Widget inspector
├── profiler.rs            # Performance profiler
└── snapshot.rs            # Snapshot tests of rendered views
```

**App Lifecycle:**

```
App::builder() → .style() → .build() → .run(view, handler)
                     │          │              │
               load CSS    create App     event loop
```

**Event Loop** (`event_loop.rs`), one pass:

1. Apply a CSS hot reload, if a watched file changed (`hot-reload` feature).
2. Read the next event. When there is no input, this is an `Event::Tick`.
3. Apply signal changes from other threads to computed values and effects.
4. Call your handler, then the default actions. A tick also advances the
   running transitions and calls each plugin's `on_tick`.
5. Draw, but only if the handler returned `true` or the app itself needs it: a
   resize, a hover or focus change, a running transition, a requested redraw.

The loop ends on `app.quit()` or a termination signal. The plugins are then
unmounted and the terminal is restored.

## Module Dependencies

`core/app` sits on top and uses every other module. The main dependencies of
the rest:

| Module | Uses |
|--------|------|
| `widget` | `render`, `style`, `layout`, `event`, `text`, `utils` |
| `dom` | `widget` (the `View` trait), `style`, `layout`, `render` |
| `layout` | `style` |
| `render` | `style` (colors), `layout` (`Rect`), `utils` |
| `event` | `layout` (`Rect`), `utils` |
| `reactive` | `utils`, `render` (only to catch panics) |

`render` and `event` wrap `crossterm`: output and input go through them.

## Data Flow

### 1. Initial Render

```
1. App::builder()...build() loads the CSS → StyleSheet, and calls on_init of the plugins
2. App::run() enters TUI mode and mounts the plugins
3. First render of the view: collects the DOM nodes
4. Compute the style of each node
5. Second render of the view: paints into the back buffer
6. Diff against the front buffer and write the changes to the terminal
```

Every later draw repeats steps 3 to 6.

### 2. User Input

```
1. EventReader reads the terminal event → Event
2. Your handler gets it and passes it to a widget, or changes the state itself
3. Signal::set() notifies its Computed and Effect subscribers
4. The handler returns true
5. The whole view is rendered again; only the changed cells are written
```

### 3. Hot Reload (CSS)

```
1. notify watches the directories of the .style() files
2. Re-read the files; skip if no text changed
3. Re-parse them (a file that fails keeps its last good sheet)
4. Rebuild the stylesheet from all sources in order (inline, files, plugins)
5. Replace it, invalidating the selector and style caches
6. Re-render
```

## Thread Model

The event loop, the handler and rendering run on the thread that called
`App::run`. The loop is synchronous and does not use tokio.

Background work runs on other threads. `use_async`, `TaskRunner` and
`WorkerHandle` start a thread for each task; `WorkerPool` and
`PooledTaskRunner` keep a fixed set. `WorkerHandle::spawn` runs a future on a
shared tokio runtime (`async` feature, on by default). Results come back
through a `Signal`, or by polling the handle, and are shown on the next draw.

## Error Handling

```rust
/// Framework-level errors
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("CSS error: {0}")]
    Css(#[from] style::ParseError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Layout error: {0}")]
    Layout(#[from] layout::LayoutError),

    #[error("Render error: {0}")]
    Render(String),

    #[error("Unexpected error: {0}")]
    Other(#[from] anyhow::Error),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, Error>;
```

## Extension Points

### Custom Widgets

```rust
pub struct MyWidget {
    // ...
}

impl View for MyWidget {
    fn render(&self, ctx: &mut RenderContext) {
        // Custom rendering logic — all draw_* coordinates are relative
        // (0,0) = top-left of the widget's area
        ctx.draw_text(0, 0, "Hello", Color::WHITE);
    }
}
```

### Custom CSS Properties

Custom properties are declared in the stylesheet, not registered from Rust.
Declare them on `:root` and read them back with `var()`:

```css
:root {
    --primary: #bd93f9;
    --bg: #282a36;
}

.button {
    color: var(--primary);
    background: var(--bg, #000000);  /* second argument is the fallback */
}
```

### Plugins

A plugin implements `Plugin` (`src/state/plugin/traits.rs`): a `name()`, and
optional hooks for init, mount, tick and unmount, extra CSS and a priority. It
is registered with `App::builder().plugin(..)`. See the
[Plugin System Guide](guides/plugins.md).
