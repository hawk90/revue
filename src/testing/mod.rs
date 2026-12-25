//! Pilot testing framework for automated UI tests.
//!
//! Test your TUI applications with simulated user interactions,
//! assertions on rendered output, and snapshot testing.
//!
//! # Features
//!
//! | Feature | Description |
//! |---------|-------------|
//! | **Key Simulation** | Simulate keyboard input |
//! | **Text Search** | Assert on rendered text |
//! | **Snapshot Testing** | Compare against golden files |
//! | **Visual Regression** | Color & style comparison |
//! | **CI Integration** | GitHub Actions, GitLab CI |
//! | **Async Support** | Test async operations |
//! | **Action Sequences** | Chain multiple actions |
//!
//! # Quick Start
//!
//! ```rust
//! use revue::prelude::*;
//! use revue::testing::{Pilot, TestApp};
//!
//! struct Counter {
//!     value: i32,
//! }
//!
//! impl View for Counter {
//!     fn render(&self, ctx: &mut RenderContext) {
//!         Text::new(format!("Count: {}", self.value)).render(ctx);
//!     }
//! }
//!
//! // The key handler returns `true` when the view changed and needs a redraw
//! let mut app = TestApp::new(Counter { value: 0 }).on_key(|key, counter| match key.key {
//!     Key::Up => {
//!         counter.value += 1;
//!         true
//!     }
//!     _ => false,
//! });
//! let mut pilot = Pilot::new(&mut app);
//!
//! pilot.press_up().press_up();
//! pilot.assert_contains("Count: 2");
//! ```
//!
//! # Pilot API
//!
//! ## Key Simulation
//!
//! ```rust
//! # use revue::prelude::*;
//! # use revue::testing::{Pilot, TestApp};
//! # let mut app = TestApp::new(Text::new(""));
//! # let mut pilot = Pilot::new(&mut app);
//! pilot
//!     .press_key(Key::Enter)       // Press Enter
//!     .press_key(Key::Char('a'))   // Type 'a'
//!     .type_text("hello")          // Type string
//!     .press_escape();             // Press Escape
//! // `type_text` records each key and then the whole text
//! assert_eq!(pilot.history().len(), 1 + 1 + (5 + 1) + 1);
//! ```
//!
//! ## Assertions
//!
//! Assertions panic on failure and return nothing, so they end a chain:
//!
//! ```rust
//! # use revue::prelude::*;
//! # use revue::testing::{Pilot, TestApp};
//! let mut app = TestApp::new(Text::new("Welcome"));
//! let pilot = Pilot::new(&mut app);
//!
//! pilot.assert_contains("Welcome");         // Text exists
//! pilot.assert_not_contains("Error");       // Text doesn't exist
//! pilot.assert_line_contains(0, "Welcome"); // Text on a row
//! pilot.assert_cell(0, 0, 'W');             // One cell
//! ```
//!
//! ## Snapshot Testing
//!
//! [`Pilot::snapshot`] saves the screen under `tests/snapshots/` on the first
//! run and compares against it afterwards; [`SnapshotManager`] does the same
//! for any buffer, in a directory you choose:
//!
//! ```rust
//! # use revue::prelude::*;
//! use revue::testing::{SnapshotManager, TestApp};
//!
//! let dir = std::env::temp_dir().join(format!("revue-doc-snapshots-{}", std::process::id()));
//! let snapshots = SnapshotManager::with_dir(&dir);
//! let app = TestApp::new(Text::new("Ready"));
//!
//! snapshots.assert_buffer_snapshot("initial_state", app.buffer()); // first run: saved
//! snapshots.assert_buffer_snapshot("initial_state", app.buffer()); // then: compared
//! assert!(snapshots.snapshot_exists("initial_state"));
//! # std::fs::remove_dir_all(&dir).ok();
//! ```
//!
//! Snapshots are stored in `tests/snapshots/` and can be updated with:
//! ```bash
//! REVUE_UPDATE_SNAPSHOTS=1 cargo test
//! ```
//!
//! ## Waiting
//!
//! ```rust
//! # use revue::prelude::*;
//! # use revue::testing::{Pilot, TestApp};
//! # let mut app = TestApp::new(Text::new("Loaded"));
//! # let mut pilot = Pilot::new(&mut app);
//! pilot
//!     .wait_ms(10)                         // Wait 10ms
//!     .wait_until(|screen| {               // Wait for condition
//!         screen.get(0, 0).is_some_and(|cell| cell.symbol == 'L')
//!     });
//! ```
//!
//! # TestApp
//!
//! [`TestApp`] wraps your view for testing:
//!
//! ```rust
//! # use revue::prelude::*;
//! use revue::testing::{TestApp, TestConfig};
//!
//! // Default 80x24 terminal
//! let app = TestApp::new(Text::new("Hi"));
//! assert_eq!((app.buffer().width(), app.buffer().height()), (80, 24));
//!
//! // Custom size
//! let config = TestConfig {
//!     width: 120,
//!     height: 40,
//!     ..Default::default()
//! };
//! let app = TestApp::with_config(Text::new("Hi"), config);
//! assert_eq!((app.buffer().width(), app.buffer().height()), (120, 40));
//! ```
//!
//! # Running `main` headless
//!
//! [`HeadlessRun`] runs a program's own `main`, unchanged, against a screen
//! buffer and a script of events: inside [`HeadlessRun::capture`],
//! `App::run` on that thread does not open the terminal, and the capture
//! returns the first and last frames.
//!
//! ```rust
//! use revue::core::app::App;
//! use revue::event::Key;
//! use revue::testing::HeadlessRun;
//! use revue::widget::Text;
//!
//! // A program's `main`, as it is
//! fn app_main() -> revue::Result<()> {
//!     App::builder()
//!         .build()
//!         .run(Text::new("Saved"), |_event, _view, _app| false)
//! }
//!
//! let run = HeadlessRun::new(80, 24)
//!     .ticks(3)
//!     .keys([Key::Down, Key::Enter])
//!     .capture(app_main);
//! assert!(run.output.is_ok());
//! assert_eq!(run.last_text(), "Saved");
//! ```
//!
//! # Action Sequences
//!
//! Build reusable action sequences:
//!
//! ```rust
//! use revue::event::Key;
//! use revue::testing::{Action, ActionSequence, KeyAction};
//!
//! let login_sequence = ActionSequence::new()
//!     .type_text("admin") // one key press per character
//!     .press(Key::Tab)
//!     .type_text("password")
//!     .press(Key::Enter);
//! assert_eq!(login_sequence.len(), 5 + 1 + 8 + 1);
//!
//! // Replay it on any driver, e.g. `Pilot::press_key`
//! let keys: Vec<Key> = login_sequence
//!     .iter()
//!     .filter_map(|action| match action {
//!         Action::Key(KeyAction::Press(key)) => Some(*key),
//!         _ => None,
//!     })
//!     .collect();
//! assert_eq!(keys[5], Key::Tab);
//! assert_eq!(keys.last(), Some(&Key::Enter));
//! ```
//!
//! # Async Testing
//!
//! [`AsyncPilot::run_with`] gives an async closure a [`Pilot`] it can use
//! across `.await`s, on the test's own runtime:
//!
//! ```rust
//! # #[cfg(feature = "async")]
//! # {
//! # use revue::prelude::*;
//! use revue::testing::AsyncPilot;
//!
//! # tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
//! // In a `#[tokio::test] async fn`:
//! AsyncPilot::run_with(Text::new("Data loaded"), async |mut pilot| {
//!     pilot.press_enter();
//!     pilot.wait_until_async(|screen| screen.get(0, 0).is_some_and(|c| c.symbol == 'D')).await;
//!     pilot.assert_contains("Data loaded");
//! })
//! .await;
//! # });
//! # }
//! ```
//!
//! Outside a runtime, [`Pilot::run_async_with`] starts one and blocks on it.
//!
//! # Visual Regression Testing
//!
//! Compares every cell, with its colors and styles:
//!
//! ```rust
//! # use revue::prelude::*;
//! use revue::testing::{VisualTest, VisualTestConfig, VisualTestResult};
//!
//! // Golden files go to `tests/golden/` unless the config names a directory
//! let dir = std::env::temp_dir().join(format!("revue-doc-golden-{}", std::process::id()));
//! let config = VisualTestConfig {
//!     update_mode: false, // `REVUE_UPDATE_VISUALS=1` turns it on
//!     ..VisualTestConfig::with_dir(&dir)
//! };
//! let test = VisualTest::with_config("button_normal", config).group("buttons");
//!
//! let app = revue::testing::TestApp::with_size(Text::new("[ OK ]").fg(Color::CYAN), 10, 1);
//! assert_eq!(test.assert_matches(app.buffer()), VisualTestResult::Created); // first run
//! assert_eq!(test.assert_matches(app.buffer()), VisualTestResult::Passed);
//! # std::fs::remove_dir_all(&dir).ok();
//! ```
//!
//! Update golden files:
//! ```bash
//! REVUE_UPDATE_VISUALS=1 cargo test
//! ```
//!
//! # CI Integration
//!
//! Detect CI environments and generate reports:
//!
//! ```rust
//! use revue::testing::{CiEnvironment, TestReport};
//!
//! let mut report = TestReport::new();
//!
//! // Run tests...
//! report.add_passed("button_test");
//! report.add_failed("modal_test", "Size mismatch");
//! assert_eq!((report.passed(), report.failed()), (1, 1));
//! assert!(report.summary().contains("modal_test: Size mismatch"));
//!
//! // Generate CI-specific output (GitHub Actions step summary, annotations)
//! fn publish(report: &TestReport) {
//!     let ci = CiEnvironment::detect();
//!     report.write_summary(&ci);
//!     report.save_artifacts(&ci).ok();
//! }
//! # let _ = publish;
//! ```
//!
//! # Best Practices
//!
//! 1. **Name snapshots descriptively**: `"login_form_with_error"` not `"test1"`
//! 2. **Test user flows**: Simulate realistic user interactions
//! 3. **Keep tests focused**: One behavior per test
//! 4. **Use wait_until for async**: Don't rely on fixed delays
//! 5. **Use visual tests for styling**: Catch color and layout regressions
//! 6. **Run in CI**: Use `CiEnvironment` for portable test reports

mod actions;
mod assertions;
pub mod ci;
pub(crate) mod headless;
pub mod mock;
mod pilot;
mod pipeline;
mod screen_text;
mod snapshot;
mod test_app;
pub mod visual;

pub use actions::{Action, ActionSequence, KeyAction, MouseAction};
pub use assertions::{Assertion, AssertionResult};
pub use headless::{HeadlessCapture, HeadlessRun};
pub use mock::{
    capture_render, mock_alt_key, mock_click, mock_ctrl_key, mock_key, mock_mouse, mock_terminal,
    mock_time, simulate_user, EventSimulator, MockState, MockTerminal, MockTime, RenderCapture,
    SimulatedEvent,
};
pub use pilot::{AsyncPilot, Pilot};
pub use pipeline::PipelineHarness;
pub use snapshot::SnapshotManager;
pub use test_app::TestApp;

// Visual regression testing
pub use visual::{
    CapturedCell, CellDiff, VisualCapture, VisualDiff, VisualTest, VisualTestConfig,
    VisualTestResult,
};

// CI integration
pub use ci::{CiEnvironment, CiProvider, TestReport, TestResult};

/// Test configuration
#[derive(Debug, Clone)]
pub struct TestConfig {
    /// Screen width
    pub width: u16,
    /// Screen height
    pub height: u16,
    /// Timeout for async operations (ms)
    pub timeout_ms: u64,
    /// Enable debug output (not read by anything)
    pub debug: bool,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            timeout_ms: 5000,
            debug: false,
        }
    }
}

impl TestConfig {
    /// Create with custom size
    pub fn with_size(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_config_default() {
        let config = TestConfig::default();
        assert_eq!(config.width, 80);
        assert_eq!(config.height, 24);
        assert_eq!(config.timeout_ms, 5000);
        assert!(!config.debug);
    }

    #[test]
    fn test_test_config_with_size() {
        let config = TestConfig::with_size(120, 40);
        assert_eq!(config.width, 120);
        assert_eq!(config.height, 40);
        assert_eq!(config.timeout_ms, 5000); // Default value
        assert!(!config.debug);
    }
}
