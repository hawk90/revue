//! `AsyncPilot::run_with` and `Pilot::run_async_with`: the closure's future
//! borrows the pilot, so it can use it across `.await`s (#1744)

use revue::event::Key;
use revue::testing::{Action, AsyncPilot, KeyAction, Pilot, TestApp};
use revue::widget::{RenderContext, View};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Shows the shared text on the first row
struct Shared(Rc<RefCell<String>>);

impl View for Shared {
    fn render(&self, ctx: &mut RenderContext) {
        ctx.draw_text(0, 0, &self.0.borrow(), revue::style::Color::WHITE);
    }
}

fn shared(text: &str) -> (Shared, Rc<RefCell<String>>) {
    let text = Rc::new(RefCell::new(text.to_string()));
    (Shared(Rc::clone(&text)), text)
}

fn is_wait(action: &Action, ms: u64) -> bool {
    matches!(action, Action::Wait(d) if *d == Duration::from_millis(ms))
}

fn is_press(action: &Action, key: Key) -> bool {
    matches!(action, Action::Key(KeyAction::Press(k)) if *k == key)
}

#[tokio::test]
async fn run_with_uses_the_pilot_before_between_and_after_awaits() {
    let (view, text) = shared("one");
    let finished = Cell::new(false);
    AsyncPilot::run_with(view, async |mut pilot| {
        // The view is rendered before the first await
        pilot.assert_contains("one");
        *text.borrow_mut() = "two".into();
        pilot.wait_ms_async(1).await;
        // Re-render after the await, through the same pilot
        pilot.press_key(Key::Enter);
        pilot.assert_contains("two");
        pilot.assert_not_contains("one");
        pilot.wait_ms_async(2).await;
        let history = pilot.history();
        assert_eq!(history.len(), 3);
        assert!(is_wait(&history[0], 1));
        assert!(is_press(&history[1], Key::Enter));
        assert!(is_wait(&history[2], 2));
        finished.set(true);
    })
    .await;
    assert!(finished.get(), "run_with returned before the closure ended");
}

#[tokio::test]
async fn run_with_runs_the_closure_once() {
    let runs = Cell::new(0);
    AsyncPilot::run_with(shared("").0, async |mut pilot| {
        pilot.wait_ms_async(1).await;
        runs.set(runs.get() + 1);
    })
    .await;
    assert_eq!(runs.get(), 1);
}

#[tokio::test]
async fn run_with_a_closure_that_never_awaits_still_runs() {
    let ran = Cell::new(false);
    AsyncPilot::run_with(shared("x").0, async |pilot| {
        pilot.assert_contains("x");
        assert!(pilot.history().is_empty());
        ran.set(true);
    })
    .await;
    assert!(ran.get());
}

#[tokio::test]
#[should_panic(expected = "missing")]
async fn run_with_passes_on_a_panic_after_an_await() {
    AsyncPilot::run_with(shared("here").0, async |mut pilot| {
        pilot.wait_ms_async(1).await;
        pilot.assert_contains("missing");
    })
    .await;
}

#[test]
fn run_async_with_blocks_and_leaves_the_history_on_the_pilot() {
    let (view, text) = shared("one");
    let mut app = TestApp::new(view);
    let mut pilot = Pilot::new(&mut app);
    pilot.run_async_with(async |pilot| {
        pilot.press_key(Key::Tab);
        *text.borrow_mut() = "two".into();
        pilot.wait_ms_async(1).await;
        pilot.press_key(Key::Enter);
        pilot.assert_contains("two");
    });
    // The pilot is the caller's: what the closure did is still there
    let history = pilot.history();
    assert_eq!(history.len(), 3);
    assert!(is_press(&history[0], Key::Tab));
    assert!(is_wait(&history[1], 1));
    assert!(is_press(&history[2], Key::Enter));
    pilot.assert_contains("two");
}

#[test]
fn run_async_with_a_closure_that_never_awaits_still_runs() {
    let mut app = TestApp::new(shared("x").0);
    let mut pilot = Pilot::new(&mut app);
    let ran = Cell::new(false);
    pilot.run_async_with(async |_pilot| ran.set(true));
    assert!(ran.get());
    assert!(pilot.history().is_empty());
}

#[test]
#[should_panic(expected = "missing")]
fn run_async_with_passes_on_a_panic_after_an_await() {
    let mut app = TestApp::new(shared("here").0);
    let mut pilot = Pilot::new(&mut app);
    pilot.run_async_with(async |pilot| {
        pilot.wait_ms_async(1).await;
        pilot.assert_contains("missing");
    });
}

#[tokio::test]
#[should_panic(expected = "Cannot start a runtime from within a runtime")]
async fn run_async_with_inside_a_runtime_panics() {
    let mut app = TestApp::new(shared("x").0);
    let mut pilot = Pilot::new(&mut app);
    pilot.run_async_with(async |_pilot| {});
}
