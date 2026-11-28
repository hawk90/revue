//! Run a program's own `main` headless: what the app is stays in `main`,
//! where it runs is chosen by the test

use crate::event::{Event, Key, KeyEvent};
use crate::render::Buffer;
use std::cell::RefCell;

/// A screen size and a script of events for every
/// [`App::run`](crate::core::app::App::run) on this thread during
/// [`capture`](Self::capture)
///
/// While `capture` runs its closure, `App::run` and
/// [`App::run_with_handler`](crate::core::app::App::run_with_handler) on the
/// calling thread do not touch the process terminal: the app draws into a
/// buffer of this size, receives the scripted events in order and nothing
/// else (no input, no `Tick` unless scripted, no signals), and returns
/// `Ok(())` when the app quits or the script ends. Outside `capture`, and on
/// other threads, `App::run` is unchanged. This is how a test runs an
/// example's or a binary's `main` as it is, the way Textual's `run_test` and
/// Bubble Tea's `WithInput`/`WithOutput` separate the program from its
/// terminal.
///
/// The script does not move the clock. Install a
/// [`MockTime`](crate::testing::MockTime) for frames that do not depend on
/// when the test runs.
///
/// ```rust
/// use revue::core::app::App;
/// use revue::event::{Event, Key};
/// use revue::testing::HeadlessRun;
/// use revue::widget::Text;
///
/// // A program's `main`, as it is
/// fn app_main() -> revue::Result<()> {
///     let mut count = 0;
///     App::builder().build().run(Text::new("ready"), |event, _view, app| {
///         if let Event::Key(key) = event {
///             count += 1;
///             if key.key == Key::Char('q') {
///                 app.quit();
///             }
///         }
///         false
///     })?;
///     assert_eq!(count, 2, "the key after 'q' is not sent");
///     Ok(())
/// }
///
/// let run = HeadlessRun::new(20, 3)
///     .ticks(2)
///     .keys([Key::Char('a'), Key::Char('q'), Key::Char('b')])
///     .capture(app_main);
/// assert!(run.output.is_ok());
/// assert_eq!(run.runs, 1);
/// assert_eq!(run.first_text(), "ready");
/// ```
#[derive(Debug, Clone)]
pub struct HeadlessRun {
    width: u16,
    height: u16,
    events: Vec<Event>,
}

/// What [`HeadlessRun::capture`] saw
#[derive(Debug)]
pub struct HeadlessCapture<R> {
    /// What the closure returned
    pub output: R,
    /// How many times `App::run` ran; each run gets the whole script
    pub runs: usize,
    /// The first frame of the first run, `None` when nothing ran
    pub first_frame: Option<Buffer>,
    /// The frame on screen when the last run ended, `None` when nothing ran
    pub last_frame: Option<Buffer>,
}

impl<R> HeadlessCapture<R> {
    /// [`first_frame`](Self::first_frame) as text, one line per row with
    /// trailing blanks trimmed; empty when nothing ran
    pub fn first_text(&self) -> String {
        self.first_frame
            .as_ref()
            .map(super::screen_text::screen_text)
            .unwrap_or_default()
    }

    /// [`last_frame`](Self::last_frame) as text, like
    /// [`first_text`](Self::first_text)
    pub fn last_text(&self) -> String {
        self.last_frame
            .as_ref()
            .map(super::screen_text::screen_text)
            .unwrap_or_default()
    }
}

impl HeadlessRun {
    /// A screen `width` columns by `height` rows, with no events yet
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            events: Vec::new(),
        }
    }

    /// Append a press of each key, without modifiers
    pub fn keys(mut self, keys: impl IntoIterator<Item = Key>) -> Self {
        self.events
            .extend(keys.into_iter().map(|key| Event::Key(KeyEvent::new(key))));
        self
    }

    /// Append these events as they are
    pub fn events(mut self, events: impl IntoIterator<Item = Event>) -> Self {
        self.events.extend(events);
        self
    }

    /// Append `count` [`Event::Tick`]s, the event the loop sends once a frame
    pub fn ticks(mut self, count: usize) -> Self {
        self.events.extend(std::iter::repeat_n(Event::Tick, count));
        self
    }

    /// Call `main` with this run installed on the calling thread, and return
    /// what it returned with the frames it drew
    ///
    /// The run is removed when `main` returns or panics; a run installed
    /// before it, by an outer `capture`, is back then.
    pub fn capture<R>(self, main: impl FnOnce() -> R) -> HeadlessCapture<R> {
        let previous = INSTALLED.with_borrow_mut(|slot| {
            slot.replace(Session {
                run: self,
                runs: 0,
                first_frame: None,
                last_frame: None,
            })
        });
        let guard = Restore(Some(previous));
        let output = main();
        let session = guard.finish();
        HeadlessCapture {
            output,
            runs: session.runs,
            first_frame: session.first_frame,
            last_frame: session.last_frame,
        }
    }
}

/// An installed run and what it saw so far
struct Session {
    run: HeadlessRun,
    runs: usize,
    first_frame: Option<Buffer>,
    last_frame: Option<Buffer>,
}

thread_local! {
    static INSTALLED: RefCell<Option<Session>> = const { RefCell::new(None) };
}

/// Puts the run installed before `capture` back, also when `main` panics
struct Restore(Option<Option<Session>>);

impl Restore {
    fn finish(mut self) -> Session {
        let previous = self.0.take().unwrap_or_default();
        INSTALLED
            .with_borrow_mut(|slot| std::mem::replace(slot, previous))
            .expect("the run capture installed")
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            INSTALLED.with_borrow_mut(|slot| *slot = previous);
        }
    }
}

/// The screen size and script of the run installed on this thread, if any
pub(crate) fn installed() -> Option<(u16, u16, Vec<Event>)> {
    INSTALLED.with_borrow(|slot| {
        slot.as_ref().map(|session| {
            (
                session.run.width,
                session.run.height,
                session.run.events.clone(),
            )
        })
    })
}

/// One `App::run` of the installed run ended with these frames
pub(crate) fn record(first: &Buffer, last: &Buffer) {
    INSTALLED.with_borrow_mut(|slot| {
        if let Some(session) = slot.as_mut() {
            session.runs += 1;
            if session.first_frame.is_none() {
                session.first_frame = Some(first.clone());
            }
            session.last_frame = Some(last.clone());
        }
    });
}
