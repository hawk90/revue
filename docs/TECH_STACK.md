# Tech Stack

What Revue builds itself, and why. Dependencies, their versions and the feature
that turns each one on are in [`Cargo.toml`](../Cargo.toml); features are
described in [Feature Flags](guides/feature-flags.md).

## Built in-tree

| Part | Where | Why not a crate |
|------|-------|-----------------|
| CSS parser and selector matching | `src/runtime/style/parser/`, `src/runtime/dom/selector/` | A terminal needs a subset of CSS, not a browser engine, and errors can point at what Revue supports. No `cssparser` or `selectors`. |
| Layout (flex, grid, block) | `src/runtime/layout/` | Sizes are whole terminal cells. No `taffy`. |
| Reactive state (`Signal`, `Computed`, effects) | `src/state/reactive/` | Keeps dependencies few and gives full control over how changes reach the app. |
| Cell buffer and diff | `src/runtime/render/` | Only changed cells are written to the terminal. |
| Terminal image protocols | `src/runtime/render/image_protocol/` | The escape sequences are written directly. |

[Architecture](ARCHITECTURE.md) describes how these parts work together, and
[Styling](guides/styling.md) lists the supported selectors and properties.

## Character width

Every cell is measured by one function, `revue::text::char_width`, for layout,
wrapping and the buffer. `CharWidthTable` is deprecated since 3.20.0 because
rendering never read it; 4.0 makes the width policy one setting (#1148).

## Compared with other frameworks

See [Framework Comparison](FRAMEWORK_COMPARISON.md).
