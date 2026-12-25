# Testing Guide

Revue provides comprehensive testing utilities for TUI applications.

## Pilot Testing Framework

Pilot allows you to test widgets by simulating user interactions.

### Basic Setup

```rust
use revue::prelude::*;
use revue::testing::{Pilot, TestApp, TestConfig};

#[test]
fn test_counter() {
    // Create test app with your widget, and pass key presses to it
    let mut app = TestApp::new(Counter::new())
        .on_key(|event, view| view.handle_key(&event.key));
    let mut pilot = Pilot::new(&mut app);

    // Simulate interactions
    pilot
        .press_key(Key::Up)
        .press_key(Key::Up)
        .assert_contains("2");
}
```

### Configuration

```rust
let config = TestConfig {
    width: 80,
    height: 24,
    ..Default::default()
};

let mut app = TestApp::with_config(MyWidget::new(), config);
```

### Custom Size

```rust
let mut app = TestApp::with_size(MyWidget::new(), 120, 40);
```

## TestApp

`TestApp` wraps a `View` widget with a virtual terminal buffer for testing.

### Construction

```rust
TestApp::new(view)                          // 80x24 default
TestApp::with_size(view, 120, 40)           // Custom size
TestApp::with_config(view, config)          // Full config
```

### Event Handlers

Register the handlers that pass events to the view, as the closure given to
`App::run` does. Without `.on_key`, a key press only renders again and never
reaches the view:

```rust
let app = TestApp::new(MyWidget::new())
    .on_key(|event, view| {
        view.handle_key(event);
        true
    })
    .on_mouse(|event, view| {
        view.handle_mouse(event);
        true
    });
```

### Buffer Access

```rust
let text = app.screen_text();               // Full screen as string
let line = app.get_line(0);                 // Single line
let ch = app.get_cell(5, 3);               // Single character
let found = app.find_text("hello");         // Find text position
let has = app.contains("world");            // Check text exists
```

## Simulating Input

### Keyboard

```rust
pilot
    .press_key(Key::Enter)           // Single key
    .press_key(Key::Char('a'))       // Character
    .type_text("hello world")        // Type string
    .press_ctrl(Key::Char('c'))      // Ctrl+C
    .press_alt(Key::Char('x'))       // Alt+X
    .press_enter()                   // Convenience methods
    .press_escape()
    .press_tab()
    .press_up()
    .press_down();
```

### Mouse

```rust
pilot
    .click(10, 5)                    // Click at position
    .double_click(10, 5)
    .scroll_up(10, 5, 1)
    .scroll_down(10, 5, 1);
```

### Click on Text

```rust
pilot.click_text("Submit");          // Find and click text
```

## Assertions

### Content Assertions

```rust
pilot.assert_contains("Hello");               // Text exists
pilot.assert_not_contains("Error");           // Text doesn't exist
pilot.assert_line_contains(0, "Title");       // Line contains text
pilot.assert_cell(0, 0, 'H');                 // Specific cell character
```

Assertions return nothing, so one can end a chain of actions but not continue it.

### Screen Comparison

```rust
pilot.assert_screen("expected full screen content");
```

### Querying

```rust
let text = pilot.screen();                  // Full screen text
let line = pilot.line(3);                   // Specific line
let ch = pilot.cell(5, 2);                 // Specific cell
let found = pilot.find_text("hello");       // (x, y) position
let has = pilot.screen_contains("world");   // Boolean check
```

## Running `main` Headless

`TestApp` tests a view. `HeadlessRun` tests a whole program as it is: the
`main` that builds the app and calls `app.run(view, handler)`. Inside
`capture`, `App::run` and `App::run_with_handler` on the calling thread do not
open the terminal. The app draws into a buffer of the given size, receives the
scripted events in order and nothing else (no input, no `Tick` unless
scripted, no signals), and `run` returns `Ok(())` when the app quits or the
script ends. Outside `capture`, `App::run` is unchanged.

```rust
use revue::event::Key;
use revue::testing::{HeadlessRun, MockTime};

#[test]
fn main_runs_headless() {
    let time = MockTime::new();
    let _clock = time.install(); // the frames do not depend on when it runs

    let run = HeadlessRun::new(80, 24)
        .ticks(3)                              // three frames' Tick events
        .keys([Key::Down, Key::Enter])         // key presses, in order
        .capture(my_app::main);

    assert!(run.output.is_ok());               // what main returned
    assert_eq!(run.runs, 1);                   // how many times App::run ran
    assert!(run.first_text().contains("Welcome"));
    insta::assert_snapshot!(run.last_text());  // first_frame/last_frame hold the buffers
}
```

`events` appends any `Event` (a resize, a mouse click). Every `App::run` in
the closure gets the whole script; `first_frame` is the first run's first
frame and `last_frame` is what was on screen when the last run ended.
`quit_by_app` says whether the last run ended because the app quit (its quit
key, `app.quit()` or Ctrl+C) rather than because the script ran out, so a test
that ends its script with the quit key proves the key works.

The script does not move the clock by itself: install a `MockTime`, and
`set_wall_clock` for dates. `clock(&time, per_tick)` advances that mock by
`per_tick` just before each scripted `Tick`, for an app that measures time
with `revue::utils::clock`:

```rust
let time = MockTime::new();
let _clock = time.install();
let run = HeadlessRun::new(80, 24)
    .clock(&time, Duration::from_secs(1))
    .ticks(10)                                 // ten seconds pass
    .capture(my_app::main);
assert!(run.quit_by_app, "it stopped by itself after its five seconds");
```

`tests/examples.rs` runs every example this way.

## Snapshot Testing

Compare widget output against saved snapshots:

```rust
#[test]
fn test_widget_snapshot() {
    let mut app = TestApp::new(MyWidget::new());
    let mut pilot = Pilot::new(&mut app);

    pilot.snapshot("my_widget_initial");

    pilot.press_key(Key::Enter);
    pilot.snapshot("my_widget_after_enter");
}
```

Snapshots are stored in `tests/snapshots/` by default.

Update snapshots when output intentionally changes:
```bash
REVUE_UPDATE_SNAPSHOTS=1 cargo test
```

### SnapshotManager

For direct snapshot control:

```rust
use revue::testing::SnapshotManager;

let manager = SnapshotManager::new();              // tests/snapshots/
let manager = SnapshotManager::with_dir("custom"); // Custom directory

manager.assert_snapshot("name", "content");
manager.assert_buffer_snapshot("name", &buffer);

// Query
manager.snapshot_exists("name");
manager.list_snapshots();
manager.delete_snapshot("name");
```

## Visual Regression Testing

Capture and compare visual output including styles and colors:

```rust
use revue::testing::{VisualTest, VisualTestConfig};

#[test]
fn test_visual_regression() {
    let test = VisualTest::new("dashboard_initial")
        .group("dashboard");

    let mut app = TestApp::new(Dashboard::new());

    // Compare the current buffer against the golden file
    test.assert_matches(app.buffer());
}
```

### Configuration

```rust
let config = VisualTestConfig::with_dir("tests/golden")
    .tolerance(5)               // Color tolerance (0=exact, 255=any)
    .generate_diff(true)        // Generate diff output on failure
    .include_styles(true)       // Compare bold, italic, underline
    .include_colors(true);      // Compare fg/bg colors

let test = VisualTest::with_config("widget_test", config);
```

Update golden files when visuals intentionally change:
```bash
REVUE_UPDATE_VISUALS=1 cargo test
```

### Visual Capture

Capture detailed visual state for comparison:

```rust
use revue::testing::VisualCapture;

let capture = VisualCapture::from_buffer(&buffer, true, true);
let cell = capture.get(5, 3);  // CapturedCell with symbol, colors, styles

// Compare two captures
let diff = capture.diff(&other_capture, 0);
if diff.has_differences() {
    println!("{}", diff.summary());
}
```

## Action Sequences

`ActionSequence` builds a list of test actions. Nothing plays it on a `Pilot`
yet: the test reads the actions and runs them itself.

```rust
use revue::testing::ActionSequence;

let login_sequence = ActionSequence::new()
    .type_text("admin")
    .press(Key::Tab)
    .type_text("password")
    .press(Key::Enter);

let nav_sequence = ActionSequence::new()
    .press(Key::Down)
    .press(Key::Down)
    .press(Key::Enter);
```

### Action Types

```rust
use revue::testing::{Action, KeyAction, MouseAction};

// Key actions
KeyAction::press(Key::Enter)
KeyAction::press_ctrl(Key::Char('c'))
KeyAction::press_alt(Key::Char('x'))
KeyAction::type_text("hello")

// Mouse actions
MouseAction::click(10, 5)
MouseAction::double_click(10, 5)
MouseAction::right_click(10, 5)
MouseAction::drag(0, 0, 10, 10)
MouseAction::move_to(5, 5)

// Timing
Action::Wait(Duration::from_millis(100))
Action::Resize(120, 40)
```

## Async Testing

### AsyncPilot

Test async views (needs the `async` feature). `AsyncPilot::run_with` builds a
test app for the view and gives an async closure a pilot it can use across
`.await`s:

```rust
use revue::event::Key;
use revue::testing::AsyncPilot;

#[tokio::test]
async fn test_async_view() {
    AsyncPilot::run_with(MyAsyncView::new(), async |mut pilot| {
        pilot.press_key(Key::Enter);
        pilot
            .wait_until_async(|buf| buf.get(0, 0).is_some_and(|c| c.symbol == 'D'))
            .await;
        pilot.assert_contains("Data loaded");
    })
    .await;
}
```

Outside an async test, `Pilot::run_async_with` starts a runtime and blocks on
the closure:

```rust
let mut app = TestApp::new(MyAsyncView::new());
let mut pilot = Pilot::new(&mut app);
pilot.run_async_with(async |pilot| {
    pilot.wait_ms_async(100).await;
    pilot.assert_contains("Data loaded");
});
```

`AsyncPilot::run` and `Pilot::run_async` are deprecated since 3.20: their
future cannot borrow the pilot.

### Waiting

```rust
// Sleep for a fixed duration; this does not render again
pilot.wait_ms(500);

// Render again every 10 ms until the condition holds; panics after a timeout
pilot.wait_until(|buffer| buffer.get(0, 0).is_some_and(|c| c.symbol == 'R'));
```

## Mock Utilities

### MockTerminal

Virtual terminal for testing without a real terminal:

```rust
use revue::testing::mock_terminal;

let terminal = mock_terminal(80, 24);
assert_eq!(terminal.size(), (80, 24));
let buffer = terminal.buffer();
terminal.resize(120, 40);
```

### MockTime

Control time progression in tests:

```rust
use revue::testing::mock_time;

let time = mock_time();
assert_eq!(time.elapsed_ms(), 0);

time.advance_ms(500);
assert_eq!(time.elapsed_ms(), 500);

time.advance_secs(2);
assert_eq!(time.elapsed_ms(), 2500);

time.reset();
assert_eq!(time.elapsed_ms(), 0);
```

`install` makes it the clock of the current thread until the guard is dropped.
Animations, timers, toasts, debouncing and undo grouping then move only when it
advances, so a test does not sleep. Tests running side by side do not share it,
and a worker thread keeps the real time. A custom widget reads the same clock
through `revue::utils::clock::now` and `since`.

```rust
use revue::testing::mock_time;
use revue::widget::Stopwatch;

let time = mock_time();
let _clock = time.install();

let mut stopwatch = Stopwatch::new();
stopwatch.start();
time.advance_ms(1234);
stopwatch.update();
assert_eq!(stopwatch.elapsed_millis(), 1234);
```

The time of day is separate: without more, it stays the real one even while
the mock is installed. `set_wall_clock` fixes it at an instant and a UTC offset
(seconds east of UTC, so the date does not depend on the machine's time zone),
and from then on advancing the mock moves it too. `Date::today`, `Time::now`,
`DateTimePicker::new`, the range picker presets, time-series ranges and
time-travel snapshots read it; a custom widget reads it through
`revue::utils::clock::wall_now`.

```rust
use revue::testing::mock_time;
use revue::widget::{Date, Time};
use std::time::{Duration, UNIX_EPOCH};

let time = mock_time();
// 2024-12-31 23:30 UTC, one hour east of UTC: already 00:30 on New Year's Day
time.set_wall_clock(UNIX_EPOCH + Duration::from_secs(1_735_687_800), 3600);
let _clock = time.install();
assert_eq!(Date::today(), Date::new(2025, 1, 1));
assert_eq!(Time::now(), Time::new(0, 30, 0));

time.advance_secs(24 * 3600);
assert_eq!(Date::today(), Date::new(2025, 1, 2));
```

### MockState

Track state changes:

```rust
use revue::testing::MockState;

let state = MockState::new(0);
assert_eq!(state.value(), 0);

state.set(42);
assert_eq!(state.value(), 42);
assert_eq!(state.change_count(), 1);

state.update(|v| *v += 1);
assert_eq!(state.value(), 43);
assert_eq!(state.change_count(), 2);

state.reset_count();
assert_eq!(state.change_count(), 0);
```

### EventSimulator

Build event sequences fluently:

```rust
use revue::testing::simulate_user;

let mut sim = simulate_user()
    .type_text("hello")
    .tab()
    .type_text("world")
    .enter()
    .click(10, 5)
    .wait_ms(100);

while let Some(event) = sim.poll_event() {
    // Process simulated events
}
```

### RenderCapture

Capture and inspect render output:

```rust
use revue::testing::capture_render;

let mut capture = capture_render(80, 24);
// ... render into capture.buffer_mut() ...

assert!(capture.contains("Hello"));
let pos = capture.find("World");
let ch = capture.char_at(0, 0);

// Diff two captures
let changes = capture.diff(&other);
```

## CI Integration

Revue detects CI environments automatically:

```rust
use revue::testing::{CiEnvironment, TestReport};

let ci = CiEnvironment::detect();
// ci.provider: GitHubActions, GitLabCi, CircleCi, etc.
// ci.is_ci: true in CI, false locally
// ci.branch: current branch name
// ci.commit: commit SHA
// ci.pr_number: PR number if applicable
```

### Test Reports

Generate reports for CI:

```rust
let mut report = TestReport::new();

report.add_passed("widget_render");
report.add_failed("modal_close", "Expected 'Closed' but found 'Open'");
report.add_metadata("duration", "1.5s");

println!("{}", report.summary());
// Visual Tests: 1 passed, 1 failed, 2 total

// Output as markdown
let md = report.to_markdown();

// CI-specific output
let ci = CiEnvironment::detect();
report.write_summary(&ci);
report.save_artifacts(&ci).ok();
```

## Testing Patterns

### Testing Event Handlers

```rust
#[test]
fn test_navigation() {
    // A view that shows "Selected: <item>" and moves on Up and Down
    let mut app = TestApp::new(MyWidget::new())
        .on_key(|event, view| view.handle_key(&event.key));
    let mut pilot = Pilot::new(&mut app);

    pilot.press_down();
    pilot.assert_contains("Selected: Item 2");

    pilot.press_up();
    pilot.assert_contains("Selected: Item 1");  // Back to first
}
```

### Testing Forms

```rust
#[test]
fn test_form_validation() {
    let mut app = TestApp::new(LoginForm::new())
        .on_key(|event, view| view.handle_key(&event.key));
    let mut pilot = Pilot::new(&mut app);

    // Empty submit shows error
    pilot.press_enter();
    pilot.assert_contains("Required");

    // Fill form
    pilot
        .type_text("user@example.com")
        .press_tab()
        .type_text("password123")
        .press_enter();

    pilot.assert_contains("Success");
}
```

### Testing Async Operations

```rust
#[test]
fn test_async_loading() {
    let mut app = TestApp::new(DataLoader::new());
    let mut pilot = Pilot::new(&mut app);

    pilot.assert_contains("Loading");
    // 'D' of "Data loaded" in the first cell
    pilot.wait_until(|buf| buf.get(0, 0).is_some_and(|c| c.symbol == 'D'));
    pilot.assert_contains("Data loaded");
}
```

### Testing Resize

```rust
#[test]
fn test_responsive_layout() {
    let mut app = TestApp::new(Dashboard::new());
    let mut pilot = Pilot::new(&mut app);

    // Full width
    pilot.assert_contains("Sidebar");

    // Narrow width - sidebar collapses
    pilot.resize(40, 24);
    pilot.assert_not_contains("Sidebar");
}
```

## DevTools for Debugging

The app mounts and draws the panels in `revue::devtools` itself; see
[App Builder › devtools](app-builder.md#devtoolsenabled).

## Environment Variables

| Variable | Purpose |
|----------|---------|
| `REVUE_UPDATE_SNAPSHOTS=1` | Update snapshot files instead of comparing |
| `REVUE_UPDATE_VISUALS=1` | Update visual golden files instead of comparing |
| `REVUE_NO_BROWSER=1` | Suppress launching the system browser/opener (e.g. from the `Link` widget). Input is still validated and success is still reported, but no process is spawned — useful for demos, tests, and CI. |

## Best Practices

### 1. Test Behavior, Not Implementation

```rust
// Good: Test what user sees
pilot.assert_contains("Item added");

// Bad: Test internal state directly
assert_eq!(app.state.items.len(), 1);
```

### 2. Use Descriptive Snapshot Names

```rust
// Good
pilot.snapshot("todo_list_with_3_items_first_selected");

// Bad
pilot.snapshot("test1");
```

### 3. Test Edge Cases

```rust
#[test]
fn test_empty_list() {
    // The view shows "No items" itself: an empty `List` draws nothing
    let mut app = TestApp::new(MyWidget::new());
    let mut pilot = Pilot::new(&mut app);
    pilot.assert_contains("No items");
}

#[test]
fn test_long_text_truncation() {
    let long_text = "a".repeat(1000);
    let mut app = TestApp::new(Text::new(long_text));
    // ...
}
```

### 4. Isolate Tests

Each test should start with fresh state:

```rust
fn create_test_app() -> TestApp<MyWidget> {
    TestApp::new(MyWidget::new())
}

#[test]
fn test_a() {
    let mut app = create_test_app();
    // ...
}

#[test]
fn test_b() {
    let mut app = create_test_app();
    // ...
}
```

### 5. Use MockTime for Timing-Dependent Tests

```rust
#[test]
fn test_animation() {
    let time = mock_time();
    let _clock = time.install();
    let mut app = TestApp::new(AnimatedWidget::new());

    Pilot::new(&mut app).assert_contains("Frame 1");
    time.advance_ms(500);
    app.render(); // advancing the clock does not render by itself
    Pilot::new(&mut app).assert_contains("Frame 2");
}
```

## See Also

- [State Management Guide](state.md) - Signals and reactive primitives
- [Store Guide](store.md) - Testing stores with MockState
