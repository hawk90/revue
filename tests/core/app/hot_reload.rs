//! `HotReload`'s auto traits are the same on every OS (#1414)

use revue::core::app::HotReload;
use std::panic::{RefUnwindSafe, UnwindSafe};

fn unwind_safe<T: UnwindSafe + RefUnwindSafe>() {}

#[test]
fn hot_reload_is_unwind_safe_on_every_os() {
    // notify's macOS watcher is not unwind safe; the Linux one is.
    unwind_safe::<HotReload>();
}

#[test]
fn hot_reload_can_be_used_inside_catch_unwind() {
    // The closure borrows the watcher, which needs RefUnwindSafe.
    let reload = HotReload::new().unwrap();
    let result = std::panic::catch_unwind(|| reload.watched_paths().len());
    assert_eq!(result.unwrap(), 0);
}

// The signatures name notify 8's error (3.x); the watching is notify 9's
// (#1323). Its errors arrive converted, with their kind and paths.

#[test]
fn watching_a_missing_path_is_path_not_found() {
    let mut reload = HotReload::new().unwrap();
    // Relative, inside the package, so path validation lets it through.
    let missing = std::path::Path::new("target/hot-reload-no-such-file.css");
    let error = reload.watch(missing).unwrap_err();
    assert!(
        matches!(error.kind, notify8::ErrorKind::PathNotFound),
        "{error:?}"
    );
    assert!(reload.watched_paths().is_empty());
}

#[test]
fn unwatching_an_unwatched_path_is_watch_not_found() {
    let mut reload = HotReload::new().unwrap();
    let error = reload.unwatch("src").unwrap_err();
    assert!(
        matches!(error.kind, notify8::ErrorKind::WatchNotFound),
        "{error:?}"
    );
}
