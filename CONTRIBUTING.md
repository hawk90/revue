# Contributing to Revue

Thank you for your interest in contributing to Revue! We welcome contributions of all kinds.

---

## Development Setup

### Prerequisites

```bash
# Rust (1.95+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Optional: typos (spell checker)
cargo install typos-cli
```

**What 1.95 covers.** It is the floor for building `revue` with **any
combination of features** — no features, the defaults, or `--all-features` —
and the `MSRV (1.95)` CI job checks all three. The highest floor among the
dependencies is `sysinfo`'s 1.95. Contributors should use the pinned toolchain
in `rust-toolchain.toml`; the MSRV job keeps the floor honest for consumers.

### Project Setup

```bash
git clone https://github.com/hawk90/revue.git
cd revue
scripts/bootstrap.sh   # one-shot local setup: pinned toolchain, cargo fetch, lefthook hooks

# Verify build
cargo build
cargo test
```

---

## Git Workflow

We use a **simplified trunk-based flow** (no develop/release branches):

```
main (protected, always deployable)
  │
  └── feature branches → PR → squash merge → main
```

### Branch Strategy

```
main (protected)
  │
  ├── feat/*      New features
  ├── fix/*       Bug fixes
  ├── docs/*      Documentation
  ├── refactor/*  Refactoring
  ├── perf/*      Performance improvements
  ├── test/*      Tests
  ├── examples/*  Example applications
  └── chore/*     Configuration, dependencies
```

### Branch Naming

```bash
# Format
<type>/<short-description>

# Examples
feat/add-button-component
fix/memory-leak-in-parser
docs/update-api-reference
refactor/simplify-layout-engine
```

### Commit Messages

We follow [Conventional Commits](https://www.conventionalcommits.org/).

```bash
# Format
<type>(<scope>): <description>

# Examples
feat(widget): add Button component
fix(parser): resolve memory leak in CSS parser
docs(readme): add installation guide
refactor(layout): simplify flexbox calculation
perf(render): optimize diff algorithm
test(button): add click event tests
chore(deps): update crossterm to 0.28

# Breaking changes - add ! before the colon
feat(api)!: change View trait signature
```

**The description must not start with a capital letter.** CI enforces this on
the PR title with `subjectPattern: ^(?![A-Z]).+$`, and a squash merge takes the
PR title as the commit message — so `feat(event): Tab moves focus` fails and
`feat(event): move focus with Tab` passes. Rewrite the sentence rather than
lowercasing a proper noun. The `commit-msg` hook checks the same rule on the
first line of every commit.

**Types:**

| Type | Description |
|------|-------------|
| `feat` | A new feature |
| `fix` | A bug fix |
| `docs` | Documentation only changes |
| `style` | Code formatting (no functional changes) |
| `refactor` | Code refactoring (no functional changes) |
| `perf` | Performance improvements |
| `test` | Adding or updating tests |
| `build` | Build system changes |
| `ci` | CI configuration changes |
| `chore` | Other changes |
| `revert` | Revert a commit |

### PR Workflow

1. Create a feature branch from `main`
2. Make changes, commit with conventional commits
3. Push and open a PR
4. CI runs automatically (see [CI Checks](#ci-checks))
5. Get review and approval
6. Squash and merge

### Merge Strategy

- **Squash and merge** is used to maintain a clean history
- The PR title becomes the final commit message
- Delete branch after merge

---

## Code Quality

### Pre-commit Checks

Run these before committing:

```bash
# Format code
cargo fmt

# Lint
cargo clippy --all-features --all-targets -- -D warnings

# Run tests
cargo test --all-features

# Optional: check typos
typos
```

### CI Checks

PRs must pass all CI checks:

- `cargo fmt --all -- --check`
- `cargo clippy --all-features --all-targets -- -D warnings`
- `cargo nextest run --all-features --tests` on each OS, and the doc tests
- clippy and tests with `--no-default-features`
- the MSRV build (Rust 1.95) and `cargo doc`
- the standalone crates (`revue-cli`, `tools/dupfind`) and a project made by `revue new`
- `cargo-deny` (license and security)
- `typos` (spell check)
- `actionlint` (workflow files under `.github/workflows/`, with shellcheck on their `run:` scripts)
- `scripts/public-api.sh` (public API snapshot, see below)
- Instructions (instruction counts, see below)

The Mutants jobs also run on PRs but only report (see below).

### Public API Snapshot

`tests/public-api.txt` lists every public item, as `cargo public-api` prints it
but shorter: a type's methods, fields and variants are indented under it without
the type path, and its auto traits share one line (`auto revue::widget::Button:
Send Sync ...`). `scripts/public-api-format.py decode` gives back the tool's exact
lines. CI fails when the snapshot is not the current API:

```bash
# once: the pinned nightly and tool (versions at the top of the script)
rustup toolchain install nightly-2026-10-07 --profile minimal
cargo install cargo-public-api --version 0.52.0 --locked

scripts/public-api.sh          # check
scripts/public-api.sh --bless  # rewrite the snapshot; commit it with the change
```

Adding items is fine: bless and commit the snapshot in the same PR, so reviewers
see each addition. Removing or changing a line breaks callers, so 3.x does not do
it (deprecate instead); CI fails such a PR unless its title is marked breaking
(`feat!:`).

### Instruction Benchmarks

`benches/instructions.rs` counts the instructions of the frame path, DOM
build and reconcile, CSS, layout and the main widgets under Callgrind
([gungraun](https://crates.io/crates/gungraun)). The Instructions job runs them
on the base branch and on the PR, and fails when a benchmark costs more than 5%
over the base. A change that has to cost more gets the `perf-accepted` label
(then re-run the job); the counts are still reported.

They need Linux, Valgrind and `gungraun-runner` of the same version as the
`gungraun` dev-dependency:

```bash
cargo install gungraun-runner --version 0.20.1 --locked
cargo bench --all-features --bench instructions
```

The Criterion benches (`cargo bench --bench frame` and the others) stay for
wall-clock time on one machine.

### Mutants on Changed Lines

The Mutants jobs run [cargo-mutants](https://mutants.rs) on the lines a PR
changes under `src/` (test files left out): each mutant is a small change to
the code, such as `<` to `<=`, and a mutant that no test fails on is a boundary
no test checks. The surviving (missed) mutants are listed in each shard's job
summary, and `mutants.out` is uploaded as the `mutants-<shard>` artifact. The
tests are the unit tests plus `tests/<module>.rs` of each module the diff
touches, so a survivor is a lead: another test binary may still catch it.

The jobs report and do not fail on survivors, and they are not part of CI Gate,
so they are not required; they become required once the survivor rate on real
PRs is known. A PR gets one shard (a runner) per 40 mutants, at most 4, and
each shard stops after 100 minutes and reports what it tested. A run over the whole
crate takes hours, so it is not part of PR CI.

Locally (cargo-mutants 27.1.0, as CI installs it):

```bash
cargo install cargo-mutants --version 27.1.0 --locked
dir=$(mktemp -d)
scripts/mutants.sh plan origin/main "$dir"   # prints the mutant count and the tests
cargo mutants --in-diff "$dir/pr.diff" --all-features --test-tool nextest \
  --cap-lints true -o "$dir" -- --lib --test widget   # the tests `plan` printed
scripts/mutants.sh summary "$dir" 0 1 $?
```

### Code Guidelines

#### 1. Document Public APIs

All public items must have documentation:

```rust
/// Creates a new button with the given label.
///
/// # Examples
///
/// ```
/// use revue::widget::Button;
/// let button = Button::new("Click me");
/// ```
///
/// # Arguments
///
/// * `label` - The text to display on the button
///
/// # Returns
///
/// A new Button widget
pub fn new(label: impl Into<String>) -> Self { ... }
```

#### 2. Use `thiserror` for Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid syntax at line {line}")]
    InvalidSyntax { line: usize },

    #[error("unexpected token: {0}")]
    UnexpectedToken(String),
}
```

#### 3. Use `Result` for Fallible Operations

```rust
pub fn parse_css(input: &str) -> Result<StyleSheet, ParseError> {
    // ...
}
```

#### 4. Prefer Builder Pattern for Widgets

```rust
pub struct Button {
    label: String,
    variant: ButtonVariant,
    // ...
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Default,
            // ...
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
}
```

A widget reports what happened as a return value (`Button::handle_key` returns
`true` when it was pressed), so most widgets take no callbacks.

#### 5. Module Documentation

Each module should have a top-level doc comment:

```rust
//! Button widget for clickable actions
//!
//! This module provides the Button widget and related types.
//!
//! # Examples
//!
//! ```rust,ignore
//! use revue::widget::Button;
//!
//! let button = Button::new("Click me").primary();
//! ```
```

#### 6. Splitting a Large File

Split a file when it holds code that changes for different reasons: a
widget's types, builders, state changes, input handling and rendering, two or
more of them each tens of lines long. Leave it whole when the size comes from
one job, such as one parser or one layout algorithm.

Follow the shape nearby widgets already use. A large widget becomes a
directory with `types.rs`, `core.rs` (the struct and its constructor),
`builders.rs`, `render.rs` (the `View` impl), input (`handler.rs` or
`key_handling.rs`, `mouse.rs`) and state changes (`navigation.rs`,
`editing.rs`, `selection.rs`); see `input` and `code_editor`. A widget with
several concepts gets a folder per concept, each with its own builders, state
and computation, as in `datagrid/{columns,rows,input,view}/`. Its tests
follow the same shape.

---

## Testing Guidelines

### A Test That Fails

Do not merge a failing test behind `#[ignore]`. An ignored test reads as
coverage and hides that the behavior is wrong. Fix the behavior and land the
test with the fix, keeping the behavior change in a commit of its own so one
revert undoes it.

### Test Coverage

- Aim for >80% code coverage
- Write unit tests for all public functions
- Write integration tests for complex interactions
- Use `#[test]` for simple tests
- Use `#[tokio::test]` for async tests

### Test Organization

Tests that need private fields or functions go in a `#[cfg(test)] mod tests`
next to the code. Everything that can use the public API goes in `tests/`,
which mirrors the modules of `src/` (`tests/widget/`, `tests/runtime/`, ...).

### Property-Based Testing

For functions with simple input/output relationships, consider property-based testing:

```rust
#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_roundtrip(input in any::<String>()) {
            let parsed = parse(&input);
            prop_assert_eq!(input, parsed);
        }
    }
}
```

### Fuzzing

A parser entry point (CSS, markup, ANSI, markdown, mermaid, JSON, CSV, key
bindings, queries, syntax highlighting) goes in
`tests/fault/parsers/targets.rs`: the fault layer runs it on every
`cargo nextest run`, and the `fuzz/` crate runs the same function under
libFuzzer every night (`.github/workflows/fuzz.yml`). A new target there
also needs a file in `fuzz/fuzz_targets/` and a `[[bin]]` in
`fuzz/Cargo.toml`. To run one locally (nightly and `cargo install
cargo-fuzz`):

```bash
cd fuzz
cargo +nightly run --release --bin seed -- corpus dicts
cargo +nightly fuzz run css corpus/css -- -dict=dicts/css.dict -max_total_time=60
```

An input that crashes a target goes into `corpus()` in that file, with
the fix.

---

## Documentation Guidelines

### Rust Doc Comments

- Use `///` for item documentation
- Use `//!` for module-level documentation
- Include examples for all public APIs
- Use proper markdown formatting

### Examples

All examples in documentation should:

- Compile and run correctly
- Demonstrate real usage
- Include necessary imports
- Show expected output

---

## Project Structure

```
revue/
├── src/
│   ├── core/app/      # Application lifecycle, event loop, routing
│   ├── runtime/       # dom, event, layout, render, style
│   ├── state/         # reactive, patterns, plugin, tasks, worker
│   ├── widget/        # Widget implementations
│   ├── text/          # Text wrapping, width and bidi
│   ├── query/         # Query DSL
│   ├── validation/    # Validators
│   ├── a11y/          # Accessibility tree and backends
│   ├── devtools/      # Inspector, profiler, time travel
│   ├── testing/       # TestApp, Pilot, snapshots
│   ├── utils/         # Utility functions
│   ├── prelude.rs     # `revue::prelude` re-exports
│   └── lib.rs         # Library root
├── docs/              # Documentation
├── examples/          # Example applications
├── tests/             # Integration tests
├── benches/           # Criterion and instruction benchmarks
├── fuzz/              # Fuzz targets
├── revue-cli/         # The `revue` command
├── revue-macros/      # `#[derive(Store)]`
└── Cargo.toml         # Package manifest
```

---

## PR Checklist

Before submitting a PR:

- [ ] Run `cargo fmt`
- [ ] Run `cargo clippy --all-features --all-targets -- -D warnings` with no warnings
- [ ] Run `cargo test --all-features` and all tests pass
- [ ] Update documentation for public API changes
- [ ] Add tests for new functionality
- [ ] Note breaking changes in PR description (use `feat!:` or `BREAKING CHANGE:`)

---

## Release Process

Releases are fully automated via [Release Please](https://github.com/googleapis/release-please):

1. PR is merged to `main`
2. Release Please analyzes commits
3. Release PR is automatically created (version bump + CHANGELOG)
4. When Release PR is merged:
   - GitHub Release created
   - Published to crates.io

Version is determined automatically based on Conventional Commits:
- `fix:` → patch (0.1.0 → 0.1.1)
- `feat:` → minor (0.1.0 → 0.2.0)
- `feat!:` or `BREAKING CHANGE:` → major (0.1.0 → 1.0.0)

---

## Issues, Labels and Milestones

Each field answers one question, so nothing is recorded twice.

**Milestone: when does it ship?** One milestone is one release.
- A bug fix that adds no public API and deprecates nothing goes to a patch (3.x.Y).
- Anything else that keeps 3.x compatible goes to a minor (3.X.0). A breaking change goes to the next major.
- `Tooling` holds CI, release and repository work that ships in no version.
- Internal audits and tracking issues that belong to no release have no milestone.

**Type: what kind of work?** Exactly one: `bug`, `feature`, `refactor`, `performance`, `tests`, `documentation`, `ci`, or `design` (a decision to settle before the code).

**Area: where in the code?** Exactly one, the area where the fix goes. Audits and tracking issues have none.

| Label | Covers |
|---|---|
| `widget` | Widgets |
| `layout` | Layout engine and layout containers |
| `style` | CSS parsing, themes and animation |
| `dom` | DOM tree, selectors and cascade |
| `render` | Buffer, terminal output, text and images |
| `reactive` | Signals, stores and state patterns |
| `event` | Events, focus, keys and accessibility |
| `core` | App loop, screens, workers, plugins and shared helpers |
| `tools` | CI, CLI, devtools, test helpers and editor extensions |

**4.0 phase:** an open 4.0.0 issue also has one of `4.0-P0` to `4.0-P7`, the phase in which it can be closed. The order is in [#1151](https://github.com/hawk90/revue/issues/1151).

**Status, only when it applies:** `needs-info` (waiting for the reporter; after 60 quiet days it becomes `stale`, and 14 days later it closes), `good first issue`, `help wanted`.

Pull requests need no type or area label: the title has both. `perf-accepted`, `dependencies` and `autorelease: *` are read or set by automation. Before adding a label, name the question it answers that no field above does.

---

## Getting Help

- **[GitHub Issues](https://github.com/hawk90/revue/issues)** - Bug reports and feature requests
- **[GitHub Discussions](https://github.com/hawk90/revue/discussions)** - Questions and discussions
- **[Documentation](https://docs.rs/revue)** - API reference

Look for issues labeled `good first issue` to get started!

---

## Code of Conduct

Be respectful, inclusive, and constructive. We're all here to build something great together.

---

## License

By contributing to Revue, you agree that your contributions will be licensed under the [MIT License](LICENSE).
