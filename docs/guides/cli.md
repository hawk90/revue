# CLI Guide

The Revue CLI (`revue`) provides development tools for building terminal UI applications.

The CLI is released with the framework under the same version: `revue --version`
prints it, and the projects `revue new` writes depend on that release line
(CLI 3.15.0 writes `revue = "3.15"`).

## Installation

The CLI is not on crates.io; install it from the repository:

```bash
cargo install --git https://github.com/hawk90/revue revue-cli
```

This builds the `main` branch. To install the CLI of a release, add its tag
(`--tag v<version>`, as listed on the GitHub releases page).

## Commands Overview

| Command | Description |
|---------|-------------|
| `revue new` | Create a new project |
| `revue dev` | Run the app; rebuild and restart it on change |
| `revue build` | Build the project (`--release` for a release build) |
| `revue add` | Add components/patterns |
| `revue snapshot` | Run snapshot tests |
| `revue inspect` | Run the app with `REVUE_INSPECTOR` set |
| `revue themes` | List available themes |
| `revue theme` | Install a theme |
| `revue docs` | Generate documentation |
| `revue benchmark` | Run benchmarks |
| `revue plugin` | Manage plugins |

## Project Commands

### `revue new`

Create a new Revue project.

```bash
revue new <name> [options]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-t, --template` | Project template | `basic` |
| `--no-git` | Skip git initialization | `false` |

**Templates:**

| Template | Description |
|----------|-------------|
| `basic` | Counter: a `Signal`, key handling and a stylesheet |
| `dashboard` | System monitoring dashboard: gauges, a sparkline and badges, with simulated metrics updated on `Event::Tick` |
| `todo` | Todo list: an input box, checkboxes, and All/Active/Completed filters |
| `chat` | Messaging interface: a user list with status avatars and a message input |

An unknown template name is an error that lists these.

The templates are the directories under `revue-cli/templates/`, built into
the CLI. `revue new` copies one as it is and writes `Cargo.toml` and
`.gitignore` itself: the manifest names the package after the project and
depends on the CLI's release line from crates.io (`revue = "3.15"` from CLI
3.15.0), so the project builds wherever you create it. Run it with `cargo run` from the
project root: `src/main.rs` loads `styles/main.css` relative to the working
directory. Each app shows its keys on screen; it quits with `q` (in `chat`,
where every printable key is text, with `Esc`).

**Examples:**

```bash
# Basic project
revue new my-app

# Dashboard template
revue new monitor --template dashboard

# Without git
revue new quick-test --no-git
```

**Generated structure:**

```
my-app/
├── Cargo.toml
├── src/
│   ├── main.rs
│   └── app.rs
├── styles/
│   └── main.css
├── assets/
└── .gitignore
```

### `revue dev`

Run the app and rebuild and restart it whenever its source changes.

```bash
revue dev [options]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-w, --watch <PATH>` | Also watch this file or directory (repeatable) | none |
| `--bin <NAME>` | Binary to run when the package has several | the only binary, or `default-run` |

`revue dev` always watches `src/`, `styles/`, `Cargo.toml` and `build.rs`
(those that exist), recursively. Changes under `target/`, in dot-files and
dot-directories (`.git/`), in editor swap and backup files, and to
`Cargo.lock` are ignored.

**What happens on a change:**

1. Changes are collected until the tree has been quiet for 250 ms (at most
   2 s), so one save or a `git checkout` restarts the app once.
2. A Rust change (anything under `src/`, `Cargo.toml`, `build.rs`, or a
   `--watch` path, other than a `.css` file) stops the app, rebuilds with
   `cargo build`, and starts the new binary. Build errors are printed with
   the terminal back in its normal mode; `revue dev` then waits, and the next
   save that builds starts the app again.
3. A stylesheet change (`.css`, or anything under `styles/`) is applied by the
   running app itself, without a restart, so its state survives: `revue dev`
   builds the app with revue's `hot-reload` feature and runs it with
   `REVUE_HOT_RELOAD=1`, which turns on
   [`AppBuilder::hot_reload`](app-builder.md#hot_reloadenabled) for the files
   loaded with `.style(path)`. If the project's revue predates
   `REVUE_HOT_RELOAD` (3.0.1 and earlier), or the package does not depend on
   revue directly, CSS changes restart the app instead; the banner says which
   mode is in effect.

The app owns the terminal while it runs, so `revue dev` prints nothing until
it stops. To stop the app for a restart it sends `SIGTERM` (then kills it
after 2 s) and restores the terminal itself: leaves the alternate screen,
shows the cursor, turns mouse reporting off and resets the tty settings.

**Stopping:** quit the app normally (for the templates, `q`) and `revue dev`
exits with it. If the app crashes, `revue dev` reports the exit status and
waits for the next change. While it is waiting (after a crash or a build
error), `Ctrl+C` stops it.

CSS hot reload covers stylesheet *files* added with `.style(path)`, read
relative to the working directory (the project root). Inline `.css(...)`
and stylesheets compiled in with `include_str!` change only on a rebuild:
put those under `src/` or `--watch` them.

**Examples:**

```bash
# Run with live reload
revue dev

# Also restart when files under config/ change
revue dev --watch config --watch assets/data.json

# Pick the binary in a package with several
revue dev --bin server
```

### `revue build`

Build the project.

```bash
revue build [options]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-r, --release` | Build in release mode | `false` |
| `-t, --target` | Target platform | current |

**Examples:**

```bash
# Debug build
revue build

# Release build
revue build --release

# Cross-compile
revue build --release --target x86_64-unknown-linux-gnu
```

## Component Commands

### `revue add`

Add a component or pattern to your project.

```bash
revue add <component> [options]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-n, --name` | Custom filename |

**Component Types:**

| Component | Description | Generated File |
|-----------|-------------|----------------|
| `search` | Search with filter state | `src/search.rs` |
| `form` | Form with validation | `src/form.rs` |
| `navigation` | Navigation with history | `src/navigation.rs` |
| `modal` | Modal dialog | `src/modal.rs` |
| `toast` | Toast notifications | `src/toast.rs` |
| `command-palette` | Command palette | `src/command_palette.rs` |
| `table` | Data table | `src/data_table.rs` |
| `tabs` | Tab navigation | `src/tabs.rs` |

**Examples:**

```bash
# Add search component
revue add search

# Add form with custom name
revue add form --name user_form

# Add modal
revue add modal
```

**Usage after adding:**

```rust
// main.rs
mod search;

use search::SearchComponent;
```

## Testing Commands

### `revue snapshot`

Runs `cargo test`, so all tests of the project and not only the snapshot tests.

```bash
revue snapshot [options]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-u, --update` | Set `UPDATE_SNAPSHOTS=1`, so `revue::assert_snapshot!` rewrites its files |
| `-f, --filter` | Filter tests by name |

**Examples:**

```bash
# Run all snapshot tests
revue snapshot

# Update snapshots
revue snapshot --update

# Filter specific tests
revue snapshot --filter button
```

`--update` does not reach the snapshots of `Pilot` and `SnapshotManager`. They read
`REVUE_UPDATE_SNAPSHOTS=1` (see the [Testing Guide](testing.md#snapshot-testing)).

### `revue inspect`

Runs the app with `cargo run` and the mode in the `REVUE_INSPECTOR` environment
variable. Nothing in revue reads that variable yet, so no inspector appears unless
your app reads it and mounts `revue::devtools::DevTools` itself.

```bash
revue inspect [options]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-m, --mode` | Inspector mode | `overlay` |

**Modes:**

| Mode | Description |
|------|-------------|
| `overlay` | Passed on as `REVUE_INSPECTOR=overlay` |
| `panel` | Passed on as `REVUE_INSPECTOR=panel` |

**Example:**

```bash
revue inspect --mode panel
```

## Theme Commands

### `revue themes`

List available themes.

```bash
revue themes [options]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-v, --verbose` | Show detailed info |

**Available Themes:**

| Theme | Description |
|-------|-------------|
| `dracula` | Dark theme with purple accents |
| `nord` | Arctic, north-bluish palette |
| `monokai` | Sublime Text inspired |
| `gruvbox` | Retro groove color scheme |
| `catppuccin` | Soothing pastel theme |
| `tokyo-night` | Clean Tokyo-inspired dark theme |
| `one-dark` | Atom One Dark theme |
| `solarized-dark` | Precision colors |

**Example:**

```bash
# List themes
revue themes

# Detailed info
revue themes --verbose
```

### `revue theme`

Install a theme.

```bash
revue theme <name> [--force]
```

**Example:**

```bash
revue theme dracula
```

**Generated file:** `styles/<name>.css`. If the file is already there (it may
have been edited), the command stops and leaves it; `--force` overwrites it.

**Usage:**

```rust
App::builder()
    .style("styles/dracula.css")
    .build()
```

## Documentation Commands

### `revue docs`

Generate project documentation.

```bash
revue docs [options]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-o, --output` | Copy the generated docs into this directory | none: the docs stay in `target/doc` |

**Example:**

```bash
revue docs
open target/doc/my_app/index.html

revue docs --output site
open site/my_app/index.html
```

## Benchmark Commands

### `revue benchmark`

Run Criterion benchmarks.

```bash
revue benchmark [options]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-f, --filter` | Bench target to run (`cargo bench --bench <name>`) |
| `-s, --save` | Print where Criterion put its report; Criterion writes it either way |

**Prerequisites:**

Add to `Cargo.toml`:

```toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "my_bench"
harness = false
```

**Examples:**

```bash
# Run all benchmarks
revue benchmark

# Run one bench target
revue benchmark --filter my_bench

# Also print the path of the report
revue benchmark --save
```

**Results:** `target/criterion/report/index.html`

## Plugin Commands

### `revue plugin list`

List the `revue-plugin-*` dependencies in `Cargo.toml`.

```bash
revue plugin list
```

### `revue plugin search`

Search for plugins on crates.io.

```bash
revue plugin search <query>
```

**Example:**

```bash
revue plugin search git
```

### `revue plugin install`

Install a plugin.

```bash
revue plugin install <name> [options]
```

**Options:**

| Option | Description |
|--------|-------------|
| `-v, --version` | Specific version |

**Examples:**

```bash
# Install plugin
revue plugin install git

# Specific version
revue plugin install git --version 0.2.0
```

**Usage after install:**

```rust
use revue_plugin_git::GitPlugin;

App::builder()
    .plugin(GitPlugin::new())
    .build()
```

### `revue plugin info`

Show plugin information.

```bash
revue plugin info <name>
```

### `revue plugin new`

Create a new plugin project.

```bash
revue plugin new <name>
```

**Example:**

```bash
revue plugin new my-feature
```

**Generated structure:**

```
revue-plugin-my-feature/
├── Cargo.toml
├── src/
│   └── lib.rs
└── README.md
```

**Plugin template** (shortened: the file also has `new()`, `Default`, the other
hooks and a test):

```rust
use revue::plugin::{Plugin, PluginContext};
use revue::Result;
use std::time::Duration;

pub struct MyFeaturePlugin {
    // Plugin state
}

impl Plugin for MyFeaturePlugin {
    fn name(&self) -> &str {
        "revue-plugin-my-feature"
    }

    fn on_init(&mut self, ctx: &mut PluginContext) -> Result<()> {
        ctx.log("Plugin initialized");
        Ok(())
    }

    fn on_tick(&mut self, _ctx: &mut PluginContext, _delta: Duration) -> Result<()> {
        Ok(())
    }

    fn styles(&self) -> Option<&str> {
        Some(r#".myfeature-widget { border: solid blue; }"#)
    }
}
```

## Quick Reference

```bash
# Create and run new project
revue new my-app && cd my-app && revue dev

# Add components
revue add search
revue add form --name login_form
revue add modal

# Install theme
revue theme catppuccin

# Run tests
revue snapshot
revue benchmark

# Build for release
revue build --release

# Plugin management
revue plugin search auth
revue plugin install auth
revue plugin new my-plugin
```

## See Also

- [Getting Started Tutorial](../tutorials/01-getting-started.md)
- [Plugin System Guide](plugins.md)
