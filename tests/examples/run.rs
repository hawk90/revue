//! The examples' `main`s, run headless

use revue::event::{Event, Key};
use revue::testing::{HeadlessRun, MockTime};
use serial_test::serial;
use std::fmt::Debug;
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

/// [`moves`], then `q` and a resize that only an app still running would draw
fn quit_then_resize() -> HeadlessRun {
    moves()
        .keys([Key::Char('q')])
        .events([Event::Resize(40, 10)])
}

/// Run `main` on `script` with a fixed clock; it returns `Ok`, draws once, its
/// first frame is not blank, and its first and last frames match the
/// snapshots `<name>_first` and `<name>_last`
fn check<E: Debug>(name: &str, script: HeadlessRun, main: impl FnOnce() -> Result<(), E>) {
    let time = MockTime::new();
    time.set_wall_clock(
        SystemTime::UNIX_EPOCH + Duration::from_secs(WALL_CLOCK_SECS),
        0,
    );
    let _clock = time.install();

    let run = script.capture(main);
    if let Err(e) = run.output {
        panic!("{name}: main failed: {e:?}");
    }
    assert_eq!(run.runs, 1, "{name}: App::run ran {} times", run.runs);
    let first = run.first_text();
    assert!(!first.trim().is_empty(), "{name}: the first frame is blank");
    insta::assert_snapshot!(format!("{name}_first"), first);
    insta::assert_snapshot!(format!("{name}_last"), run.last_text());
}

/// `main` of an example that opens no app: it returns without failing
fn check_no_app<T: Debug>(name: &str, main: impl FnOnce() -> T) -> T {
    let run = HeadlessRun::new(80, 24).capture(main);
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
                let script = moves();
                $(let script = $script;)?
                check(stringify!($name), script, crate::$name::main);
            }
        )*
    };
}

examples! {
    alert,
    animations,
    // Its frames are fixed; the time it prints after quitting is real
    benchmark_rendering,
    callout,
    card,
    chat,
    counter,
    // `q` quits through the app (#1632): the resize after it never comes,
    // so the last frame is still 80x24
    css_features => quit_then_resize(),
    dashboard => quit_then_resize(),
    data_explorer,
    datetime_picker,
    demo,
    drag_drop,
    form_validation,
    gallery,
    hello_world,
    ide,
    new_widgets,
    plugins,
    qrcode_generator,
    qrcode_showcase,
    reactive_form,
    showcase,
    status_indicator,
    tasks_usage,
    text_editor,
    theme_switcher,
    todo,
    worker_basic,
    worker_progress,
}

/// The slideshow reads a file named on the command line, which here is the
/// test harness's; it shows its sample presentation without one
#[test]
#[serial]
fn slideshow() {
    // `main` is the command-line front of `show`; it is built, not run
    let _ = crate::slideshow::main;
    check("slideshow", moves(), || {
        crate::slideshow::show(crate::slideshow::SAMPLE_PRESENTATION)
    });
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
