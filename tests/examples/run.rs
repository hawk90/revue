//! The examples' `main`s, run headless

use revue::event::{Event, Key, KeyEvent};
use revue::testing::{HeadlessRun, MockTime};
use serial_test::serial;
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

/// 2024-03-15 10:30:00 UTC, in UTC: dates and clocks the examples show
const WALL_CLOCK_SECS: u64 = 1_710_498_600;

/// Keys most examples use to move around, with frames before and after
fn moves() -> HeadlessRun {
    HeadlessRun::new(80, 24)
        .ticks(3)
        .keys([Key::Down, Key::Down, Key::Up, Key::Tab, Key::Right])
        .ticks(3)
}

/// [`moves`], then `quit`, the key the example says quits it. The test
/// requires the app to quit on it: a script that runs out fails (#1639).
fn moves_then(quit: Key) -> HeadlessRun {
    moves().keys([quit])
}

/// [`moves`], then Ctrl+C: the quit key of examples that take every
/// character as text
fn moves_then_ctrl_c() -> HeadlessRun {
    moves().events([Event::Key(KeyEvent::ctrl(Key::Char('c')))])
}

/// Set while an example's `main` runs
static IN_MAIN: AtomicBool = AtomicBool::new(false);

/// Make a process exit from inside an example's `main` a failure: it would
/// end the test process with the status the example chose, 0 being a pass,
/// and skip every check after it (#1632)
#[cfg(unix)]
fn fail_an_exit_from_main() {
    extern "C" fn on_exit() {
        if IN_MAIN.load(Ordering::SeqCst) {
            eprintln!("an example's main exited the process; return from main instead");
            std::process::abort();
        }
    }
    extern "C" {
        fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
    }
    static REGISTERED: std::sync::Once = std::sync::Once::new();
    // SAFETY: `on_exit` is a plain function that only reads an atomic,
    // prints and aborts
    REGISTERED.call_once(|| assert_eq!(unsafe { atexit(on_exit) }, 0));
}

#[cfg(not(unix))]
fn fail_an_exit_from_main() {}

/// Run `main` inside `run`, with an exit from it failing the test
fn capture<T>(run: HeadlessRun, main: impl FnOnce() -> T) -> revue::testing::HeadlessCapture<T> {
    /// Clears `IN_MAIN` also when `main` panics, so the test fails as a panic
    struct InMain;
    impl Drop for InMain {
        fn drop(&mut self) {
            IN_MAIN.store(false, Ordering::SeqCst);
        }
    }

    fail_an_exit_from_main();
    IN_MAIN.store(true, Ordering::SeqCst);
    let _in_main = InMain;
    run.capture(main)
}

/// Run `main` on the script `script` makes for the fixed clock; it returns
/// `Ok`, draws once, quits by itself before the script runs out, its first
/// frame is not blank, and its first and last frames match the snapshots
/// `<name>_first` and `<name>_last`
fn check<E: Debug>(
    name: &str,
    script: impl FnOnce(&MockTime) -> HeadlessRun,
    main: impl FnOnce() -> Result<(), E>,
) {
    let time = MockTime::new();
    time.set_wall_clock(
        SystemTime::UNIX_EPOCH + Duration::from_secs(WALL_CLOCK_SECS),
        0,
    );
    let _clock = time.install();

    let run = capture(script(&time), main);
    if let Err(e) = run.output {
        panic!("{name}: main failed: {e:?}");
    }
    assert_eq!(run.runs, 1, "{name}: App::run ran {} times", run.runs);
    assert!(
        run.quit_by_app,
        "{name}: the script ran out before the app quit"
    );
    let first = run.first_text();
    assert!(!first.trim().is_empty(), "{name}: the first frame is blank");
    insta::assert_snapshot!(format!("{name}_first"), first);
    insta::assert_snapshot!(format!("{name}_last"), run.last_text());
}

/// `main` of an example that opens no app: it returns without failing
fn check_no_app<T: Debug>(name: &str, main: impl FnOnce() -> T) -> T {
    let run = capture(HeadlessRun::new(80, 24), main);
    assert_eq!(run.runs, 0, "{name}: an app ran");
    run.output
}

macro_rules! examples {
    ($($name:ident $(=> $script:expr)?),* $(,)?) => {
        $(
            #[test]
            #[serial]
            fn $name() {
                #[allow(unused_variables)]
                let script = |_: &MockTime| moves_then(Key::Char('q'));
                $(let script = $script;)?
                check(stringify!($name), script, crate::$name::main);
            }
        )*
    };
}

examples! {
    alert,
    animations,
    // It quits by itself after its duration, 5 seconds unless the command
    // line says otherwise; the time it prints after quitting is real
    benchmark_rendering => |time: &MockTime| {
        HeadlessRun::new(80, 24)
            .clock(time, Duration::from_secs(1))
            .ticks(60)
    },
    callout,
    card,
    // Tab moved into the message field: Escape leaves it, then `q` quits
    chat => |_: &MockTime| moves().keys([Key::Escape, Key::Char('q')]),
    counter,
    // `q` quits through the app (#1632)
    css_features,
    dashboard,
    data_explorer,
    datetime_picker,
    demo,
    drag_drop,
    form_validation => |_: &MockTime| moves_then_ctrl_c(),
    gallery,
    hello_world,
    ide => |_: &MockTime| moves().keys([Key::Escape, Key::Char(':'), Key::Char('q'), Key::Enter]),
    new_widgets,
    plugins,
    qrcode_generator => |_: &MockTime| moves_then(Key::Escape),
    qrcode_showcase,
    reactive_form => |_: &MockTime| moves_then_ctrl_c(),
    showcase,
    // On the States tab `p` starts the pulse, which moves every 100ms of the
    // mock clock; on its sixth step the pulsing dot is off (#1640)
    status_indicator => |time: &MockTime| {
        moves()
            .clock(time, Duration::from_millis(100))
            .keys([Key::Char('1'), Key::Char('p')])
            .ticks(6)
            .keys([Key::Char('q')])
    },
    tasks_usage,
    text_editor,
    theme_switcher,
    todo => |_: &MockTime| moves_then_ctrl_c(),
    worker_basic,
    worker_progress,
}

/// The slideshow reads a file named on the command line, which here is the
/// test harness's; it shows its sample presentation without one
#[test]
#[serial]
fn slideshow() {
    // `main` hands the command line to `present`; it is built, not run
    let _ = crate::slideshow::main;
    check(
        "slideshow",
        |_| moves_then(Key::Char('q')),
        || crate::slideshow::present(None),
    );
}

/// A file it cannot read is an error from `main`, before any app runs
#[test]
#[serial]
fn slideshow_without_its_file() {
    let error = check_no_app("slideshow", || {
        crate::slideshow::present(Some("tests/examples/no such presentation.md"))
    })
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("failed to read tests/examples/no such presentation.md"),
        "{error}"
    );
}

#[test]
#[serial]
fn store() {
    check_no_app("store", crate::store::main).unwrap();
}

#[test]
#[serial]
fn test_helper_functions() {
    check_no_app("test_helper_functions", crate::test_helper_functions::main).unwrap();
}

#[test]
#[serial]
fn version() {
    check_no_app("version", crate::version::main);
}
