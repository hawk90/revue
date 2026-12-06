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

// A path that fails validation is an Io error with PermissionDenied (#1725),
// never watched.

fn assert_validation_rejects(path: &std::path::Path) {
    let mut reload = HotReload::new().unwrap();
    let error = reload.watch(path).unwrap_err();
    match &error.kind {
        notify8::ErrorKind::Io(io) => {
            assert_eq!(io.kind(), std::io::ErrorKind::PermissionDenied, "{path:?}");
            assert!(
                io.to_string().starts_with("Path validation failed: "),
                "{path:?}: {io}"
            );
        }
        other => panic!("{path:?}: expected Io, got {other:?}"),
    }
    assert!(reload.watched_paths().is_empty(), "{path:?}");
}

#[test]
fn watching_a_path_with_a_null_byte_is_permission_denied() {
    assert_validation_rejects(std::path::Path::new("src\0lib.rs"));
}

#[test]
fn watching_an_existing_path_outside_the_current_dir_is_permission_denied() {
    // The parent of the package root exists and lies outside it.
    assert_validation_rejects(std::path::Path::new(".."));
    let outside = std::env::current_dir()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    assert_validation_rejects(&outside);
}

#[test]
fn watching_a_missing_path_whose_parent_is_outside_is_permission_denied() {
    assert_validation_rejects(std::path::Path::new("../hot-reload-no-such-file.css"));
}

#[test]
fn a_missing_path_with_a_missing_parent_passes_validation() {
    // Neither exists: validation lets it through and the watcher reports it.
    let mut reload = HotReload::new().unwrap();
    let missing = std::path::Path::new("hot-reload-no-such-dir/style.css");
    let error = reload.watch(missing).unwrap_err();
    assert!(
        matches!(error.kind, notify8::ErrorKind::PathNotFound),
        "{error:?}"
    );
}
