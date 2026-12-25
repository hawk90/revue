<div align="center">

# Revue

**/rɪˈvjuː/** — *Re + Vue* — A Vue-style TUI framework for Rust

Build terminal UIs like you build web apps — with **CSS** and **reactive state**.

[![crates.io](https://img.shields.io/crates/v/revue?style=flat-square&logo=rust&logoColor=white)](https://crates.io/crates/revue)
[![docs.rs](https://img.shields.io/docsrs/revue?style=flat-square&logo=docs.rs)](https://docs.rs/revue)
[![GitHub Stars](https://img.shields.io/github/stars/hawk90/revue?style=flat-square&logo=github)](https://github.com/hawk90/revue/stargazers)

[Quick Start](#quick-start) · [Tutorials](#tutorials) · [API Docs](https://docs.rs/revue) · [GitHub](https://github.com/hawk90/revue)

</div>

---

## Quick Start

```bash
cargo add revue
```

The [README](../README.md#quick-start) has a complete counter app with its
stylesheet; [Getting Started](tutorials/01-getting-started.md) builds a first
app step by step.

---

## Tutorials

The [tutorials](tutorials/README.md) go from a first app to state, styling and
forms.

---

## Guides

| Guide | Description |
|:------|:------------|
| [App Builder](guides/app-builder.md) | Complete App Builder API reference |
| [Styling](guides/styling.md) | CSS properties, selectors, and theming |
| [Layout](guides/layout.md) | How stacks size children; `measure` and `fills` for custom widgets |
| [State Management](guides/state.md) | Reactive state with signals |
| [Forms](guides/forms.md) | Multi-step forms, dynamic fields, conditional validation, large forms |
| [Testing](guides/testing.md) | Test your TUI apps |
| [Accessibility](guides/accessibility.md) | Build inclusive apps |
| [Performance](guides/performance.md) | Optimization tips |
| [Animations](guides/animations.md) | Tween and keyframe animations |
| [Drag & Drop](guides/drag-drop.md) | Drag and drop system |
| [Plugins](guides/plugins.md) | Create and use plugins |
| [CLI](guides/cli.md) | The `revue` command: new projects, templates, dev server |
| [Error Handling](guides/error-handling.md) | Errors, panics and terminal restoration |
| [Routing](guides/routing.md) | Navigation and routing |
| [Store](guides/store.md) | Centralized state management |
| [Query](guides/query.md) | Query DSL for filtering, sorting and searching items |
| [Constructor Patterns](guides/constructor-patterns.md) | Widget construction patterns |
| [Feature Flags](guides/feature-flags.md) | Cargo feature configuration |

---

## Migration

| Guide | From |
|-------|------|
| [v3.0.0](migration/v3.0.0.md) | 2.x: CSS reaches every widget, and the APIs removed in 3.0 |
| [v0.8.0](migration/v0.8.0.md) | 0.7.x |

## Design Notes

| Document | Description |
|:---------|:------------|
| [4.0 Design Decisions](https://github.com/hawk90/revue/issues/1151) | One issue per 4.0 architecture decision: why, the decision, what is not done, and the work |
| [Anti-Pattern Catalog](anti-patterns/README.md) | Structural failure modes across 24 subsystems, each marked as observed in revue or a hypothesis, in a machine-readable [`catalog.yaml`](anti-patterns/catalog.yaml) |

---

## Widget Catalog

100+ widgets. The [README](../README.md#widgets) lists the common ones by category; the
[feature registry](specs/features.yaml) has the complete list and status ([overview](FEATURES.md)).

---

## Architecture

- [**System Architecture**](ARCHITECTURE.md) - Design overview and components
- [**Features**](FEATURES.md) - Overview and design notes (status: [specs/features.yaml](specs/features.yaml))
- [**Framework Comparison**](FRAMEWORK_COMPARISON.md) - vs Textual, ratatui, r3bl_tui, tui-realm, iocraft
- [**Tech Stack**](TECH_STACK.md) - What Revue builds itself, and why

---

## API Reference

- **[crates.io](https://crates.io/crates/revue)** — Package registry
- **[docs.rs](https://docs.rs/revue)** — Full API documentation
- **[GitHub](https://github.com/hawk90/revue)** — Source code

---

<div align="center">

**MIT License** · Built with [Rust](https://www.rust-lang.org/)

</div>
