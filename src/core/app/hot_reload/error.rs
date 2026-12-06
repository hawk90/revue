//! notify 9's errors as the notify 8 error the 3.x signatures name
//!
//! `HotReload` watches with notify 9, whose macOS backend no longer purges
//! FSEvents on every stop (#1323), but its public signatures return
//! `notify::Error` of notify 8, so 3.x keeps them as they are. 4.0 replaces it
//! with a revue error type (#801).

/// Convert a notify 9 error to the notify 8 error of the same kind
///
/// The kinds both versions have keep their kind. A configuration error, a
/// failed start and kinds notify adds later become a generic error with notify
/// 9's message for the kind. The paths are kept.
pub(super) fn to_notify8(error: notify::Error) -> notify8::Error {
    let paths = error.paths;
    let kind = match error.kind {
        notify::ErrorKind::Io(io) => notify8::ErrorKind::Io(io),
        notify::ErrorKind::PathNotFound => notify8::ErrorKind::PathNotFound,
        notify::ErrorKind::WatchNotFound => notify8::ErrorKind::WatchNotFound,
        notify::ErrorKind::MaxFilesWatch => notify8::ErrorKind::MaxFilesWatch,
        notify::ErrorKind::Generic(message) => notify8::ErrorKind::Generic(message),
        // The message of the kind alone: the paths are kept apart, and notify
        // 8's `Display` appends them.
        other => notify8::ErrorKind::Generic(notify::Error::new(other).to_string()),
    };
    notify8::Error::new(kind).set_paths(paths)
}

// KEEP HERE - Private implementation tests (the conversion is private)
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn paths() -> Vec<PathBuf> {
        vec![PathBuf::from("a.css"), PathBuf::from("dir/b.css")]
    }

    #[test]
    fn io_stays_io_with_its_error_and_paths() {
        let error = notify::Error::io(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "denied",
        ))
        .set_paths(paths());
        let converted = to_notify8(error);
        match &converted.kind {
            notify8::ErrorKind::Io(io) => {
                assert_eq!(io.kind(), std::io::ErrorKind::PermissionDenied);
                assert_eq!(io.to_string(), "denied");
            }
            other => panic!("expected Io, got {other:?}"),
        }
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn path_not_found_stays_path_not_found() {
        let converted = to_notify8(notify::Error::path_not_found().set_paths(paths()));
        assert!(matches!(converted.kind, notify8::ErrorKind::PathNotFound));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn watch_not_found_stays_watch_not_found() {
        let converted = to_notify8(notify::Error::watch_not_found().set_paths(paths()));
        assert!(matches!(converted.kind, notify8::ErrorKind::WatchNotFound));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn max_files_watch_stays_max_files_watch() {
        let converted =
            to_notify8(notify::Error::new(notify::ErrorKind::MaxFilesWatch).set_paths(paths()));
        assert!(matches!(converted.kind, notify8::ErrorKind::MaxFilesWatch));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn generic_keeps_its_message() {
        let converted = to_notify8(notify::Error::generic("boom").set_paths(paths()));
        assert!(matches!(
            &converted.kind,
            notify8::ErrorKind::Generic(message) if message == "boom"
        ));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn invalid_config_becomes_generic_with_the_config_in_the_message() {
        let config = notify::Config::default();
        let expected = format!("Invalid configuration: {config:?}");
        let converted = to_notify8(notify::Error::invalid_config(&config).set_paths(paths()));
        assert!(matches!(
            &converted.kind,
            notify8::ErrorKind::Generic(message) if *message == expected
        ));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn watch_start_failed_becomes_generic() {
        let converted =
            to_notify8(notify::Error::new(notify::ErrorKind::WatchStartFailed).set_paths(paths()));
        assert!(matches!(
            &converted.kind,
            notify8::ErrorKind::Generic(message) if message == "Failed to start watching."
        ));
        assert_eq!(converted.paths, paths());
    }

    #[test]
    fn no_paths_stay_no_paths() {
        let converted = to_notify8(notify::Error::generic("boom"));
        assert!(converted.paths.is_empty());
        // The paths are not folded into the message either.
        assert_eq!(converted.to_string(), "boom");
    }

    #[test]
    fn the_message_names_the_paths_once() {
        let converted =
            to_notify8(notify::Error::new(notify::ErrorKind::WatchStartFailed).set_paths(paths()));
        assert_eq!(
            converted.to_string(),
            format!("Failed to start watching. about {:?}", paths())
        );
    }
}
