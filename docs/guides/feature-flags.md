# Feature Flags

Revue uses Cargo feature flags to keep compile times fast and binary sizes small. Only enable what you need.

## Default Features

```toml
[dependencies]
revue = "3"  # enables: async, config
```

| Feature | Dependencies | Purpose |
|---------|-------------|---------|
| `async` | `tokio` | `WorkerHandle::spawn` and the other helpers that run futures (the event loop itself does not use tokio) |
| `config` | `serde`, `toml`, `dirs` | Configuration file loading and persistence |

## Preset Groups

For convenience, Revue provides preset feature groups:

| Preset | Includes | Use Case |
|--------|----------|----------|
| `std` | `async`, `config`, `tracing` | Standard apps with structured logging |
| `gui` | `async`, `config`, `markdown`, `image` | Rich content TUI apps |
| `all-gui` | `std` + `syntax-highlighting`, `qrcode`, `sysinfo`, `diff`, `clipboard`, `hot-reload` | Full-featured GUI apps |
| `full` | All features except `http` | Development, examples, and testing |

```toml
# Example: use the gui preset
revue = { version = "3", features = ["gui"] }
```

## Individual Features

### Content & Rendering

| Feature | Dependencies | Purpose |
|---------|-------------|---------|
| `markdown` | `pulldown-cmark` | Markdown widget for rendering rich text |
| `syntax-highlighting` | `tree-sitter-highlight` + 12 language parsers | Code syntax highlighting (Rust, Python, JS, Go, Bash, HTML, CSS, TOML, YAML, SQL, JSON, Markdown) |
| `image` | `image`, `base64` | Decodes and scales images, and encodes them for the Kitty protocol. The `Image` widget paints a placeholder; the app sends `Image::kitty_escape` itself (#2031) |
| `qrcode` | `qrcode` | QR code generation widget |

### Utilities

| Feature | Dependencies | Purpose |
|---------|-------------|---------|
| `diff` | `similar` | Diff visualization between text versions |
| `regex` | `regex` | Real regex engine for TextArea find/replace (falls back to literal search when off) |
| `sysinfo` | `sysinfo` | System information widget (CPU, memory, processes) |
| `clipboard` | `arboard` | System clipboard copy/paste support |
| `hot-reload` | `notify` | Reload `.style()` CSS files on change during development (`.hot_reload(true)` or `REVUE_HOT_RELOAD=1`; `revue dev` enables both) |
| `http` | `reqwest` | `ReqwestBackend`: sends the requests `HttpClient` queues (run it on a worker, see `examples/http_client.rs`) |

### Development

| Feature | Dependencies | Purpose |
|---------|-------------|---------|
| `tracing` | `tracing` | Structured logging and diagnostics (the app installs its own subscriber) |
| `devtools` | (none) | Turns the app's devtools flag on by default. The panels in `revue::devtools` compile without it, and the app draws them (see [App Builder](app-builder.md#devtoolsenabled)) |

## Recommendations by Use Case

### Minimal CLI Tool

```toml
# Just the defaults
revue = "3"
```

### Dashboard App

```toml
revue = { version = "3", features = ["std"] }
```

### Text Editor

```toml
revue = { version = "3", features = ["std", "syntax-highlighting", "clipboard"] }
```

### Content Viewer

```toml
revue = { version = "3", features = ["gui", "syntax-highlighting"] }
```

### Full-Featured Application

```toml
revue = { version = "3", features = ["all-gui"] }
```

### Development with Hot Reload

```toml
# In your development profile
revue = { version = "3", features = ["full"] }
```

## Build Impact

The `syntax-highlighting` feature pulls in 12 tree-sitter language parsers, which are C code to compile.

Crates in the whole dependency tree (`cargo tree` on macOS, 3.19.0; other platforms differ a little):

| Configuration | Crates |
|--------------|-------:|
| No features | ~60 |
| Default (`async`, `config`) | ~75 |
| `std` | ~80 |
| `all-gui` | ~140 |
| `gui` | ~155 |
| `full` | ~200 |

## Disabling Defaults

To start with no features and add only what you need:

```toml
revue = { version = "3", default-features = false, features = ["async"] }
```
