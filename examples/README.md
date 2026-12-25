# Examples

Run any example with:

```bash
cargo run --example <name>
```

`tests/examples.rs` runs each example's `main` headless with
`revue::testing::HeadlessRun` and snapshots its first and last frames
(`cargo nextest run --all-features --test examples`). A new example gets a
line there, and its `main` is `pub fn main` so the test can call it.

## Getting Started

| Example | Description |
|---------|-------------|
| [hello_world](hello_world.rs) | Minimal "Hello World" app |
| [counter](counter.rs) | Interactive counter with reactive state |

## Widgets

| Example | Description |
|---------|-------------|
| [gallery](gallery.rs) | Interactive widget gallery |
| [new_widgets](new_widgets.rs) | Showcase of new widget types |
| [showcase](showcase/) | Widget examples on 7 tabs (`--features full`) |
| [demo](demo.rs) | Mixed feature demonstration |
| [alert](alert.rs) | Alert levels and variants |
| [callout](callout.rs) | Callout types and variants |
| [card](card.rs) | Card layouts and variants |
| [datetime_picker](datetime_picker.rs) | Date and time picker widget |
| [status_indicator](status_indicator.rs) | Status states and styles |
| [qrcode_generator](qrcode_generator.rs) | Type a URL, see its QR code (`--features qrcode`) |
| [qrcode_showcase](qrcode_showcase.rs) | QR code rendering styles (`--features qrcode`) |

## Forms & State

| Example | Description |
|---------|-------------|
| [todo](todo.rs) | Reactive todo app with filtering |
| [reactive_form](reactive_form.rs) | Form validation with signals |
| [form_validation](form_validation.rs) | Form field validation patterns |
| [theme_switcher](theme_switcher.rs) | Runtime theme switching |

## Plugins & State

| Example | Description |
|---------|-------------|
| [plugins](plugins.rs) | Custom plugin creation and plugin communication |
| [store](store.rs) | Pinia-style centralized state management |

## Styling & Animation

| Example | Description |
|---------|-------------|
| [css_features](css_features.rs) | CSS colors, variables, text and border properties, selectors |
| [animations](animations.rs) | Tween, keyframes, spring physics, stagger |

## Applications

| Example | Description |
|---------|-------------|
| [chat](chat.rs) | Messaging interface |
| [dashboard](dashboard.rs) | System monitoring dashboard |
| [data_explorer](data_explorer.rs) | Data grid with filtering/sorting |
| [text_editor](text_editor.rs) | Text editor with vim-like keys |
| [ide](ide.rs) | Mini IDE on `dock()`: file explorer, editor tabs, terminal |
| [slideshow](slideshow.rs) | Markdown presentation slides (`--features markdown`) |

## Workers & Async

| Example | Description |
|---------|-------------|
| [worker_basic](worker_basic.rs) | Basic worker thread usage |
| [worker_progress](worker_progress.rs) | Worker with progress reporting |
| [http_client](http_client.rs) | HttpClient sending real requests on a worker (`--features http`) |

## Advanced

| Example | Description |
|---------|-------------|
| [drag_drop](drag_drop.rs) | Drag-and-drop with sortable lists and drop zones |
| [tasks_usage](tasks_usage.rs) | TaskRunner, Timer, and EventBus |
| [benchmark_rendering](benchmark_rendering.rs) | Performance stress test |
| [test_helper_functions](test_helper_functions.rs) | Helper functions of the input and list widgets |
| [version](version.rs) | Display version and build info |
