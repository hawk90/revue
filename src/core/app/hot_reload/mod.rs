//! Hot reload support for CSS stylesheets

mod error;
mod path;

use crate::constants::DEBOUNCE_FILE_SYSTEM;
use error::to_notify8;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use path::validate_path;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Hot reload event
#[derive(Debug, Clone)]
pub enum HotReloadEvent {
    /// A stylesheet was modified
    StylesheetChanged(PathBuf),
    /// A file was created
    FileCreated(PathBuf),
    /// A file was deleted
    FileDeleted(PathBuf),
    /// Watcher error
    Error(String),
}

/// Hot reload watcher configuration
pub struct HotReloadConfig {
    /// Debounce duration to avoid rapid duplicate events
    pub debounce: Duration,
    /// Watch directories recursively (files are always watched on their own)
    pub recursive: bool,
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        Self {
            debounce: DEBOUNCE_FILE_SYSTEM,
            recursive: true,
        }
    }
}

/// Hot reload watcher
///
/// Dropping it does not wait for the file-system watcher to stop: that is
/// left to a thread of its own. On macOS, notify 8's watcher stopped by asking
/// `fseventsd` for the current event id and purging up to it, and waited for
/// that; with `fseventsd` slow it took many seconds, and the thread that
/// dropped the `HotReload` (the UI thread, in an app) waited with it
/// (#1265). notify 9, which watches now, drops the purge (#1323) but still
/// joins its run-loop thread, which stops and releases the stream in
/// `fseventsd`, so the drop stays off the calling thread.
pub struct HotReload {
    /// Always `Some` until dropped
    watcher: Option<notify::RecommendedWatcher>,
    receiver: Receiver<HotReloadEvent>,
    watched_paths: Vec<PathBuf>,
    /// Per-event debounce tracking: maps `debounce_key` -> last_event_time
    /// This prevents different files (or different errors) from debouncing each other
    last_events: HashMap<String, Instant>,
    /// The latest event that arrived inside its key's debounce window, held
    /// until the window has passed: debouncing must delay a repeat, not lose
    /// it, or the last of two quick saves is never reloaded.
    deferred: HashMap<String, HotReloadEvent>,
    debounce: Duration,
    recursive: bool,
}

// notify's watcher is a different type on each OS, so `HotReload` was unwind
// safe on Linux and not on macOS (#1414). The macOS watcher misses the auto
// traits because of handles: raw CoreFoundation pointers and its run-loop
// thread's JoinHandle. The state it reads back is plain data, as in the Linux
// watcher, so say it for every OS. Unwind safety is not memory safety: no
// unsafe here.
impl std::panic::UnwindSafe for HotReload {}
impl std::panic::RefUnwindSafe for HotReload {}

impl HotReload {
    /// Create a new hot reload watcher
    ///
    /// # Errors
    ///
    /// Returns `notify::Error` (of notify 8) if the file system watcher cannot be created.
    /// This can happen if:
    /// - The operating system doesn't support file watching
    /// - The watcher limit has been reached
    /// - Insufficient permissions
    pub fn new() -> Result<Self, notify8::Error> {
        Self::with_config(HotReloadConfig::default())
    }

    /// Create with custom configuration
    ///
    /// # Errors
    ///
    /// Returns `notify::Error` (of notify 8) if the file system watcher cannot be created
    /// with the specified configuration.
    pub fn with_config(config: HotReloadConfig) -> Result<Self, notify8::Error> {
        let (tx, rx) = channel();
        let sender = tx.clone();

        let watcher =
            notify::recommended_watcher(move |result: Result<Event, notify::Error>| match result {
                Ok(event) => {
                    let reload_event = match event.kind {
                        EventKind::Modify(_) => event
                            .paths
                            .first()
                            .map(|p| HotReloadEvent::StylesheetChanged(p.clone())),
                        EventKind::Create(_) => event
                            .paths
                            .first()
                            .map(|p| HotReloadEvent::FileCreated(p.clone())),
                        EventKind::Remove(_) => event
                            .paths
                            .first()
                            .map(|p| HotReloadEvent::FileDeleted(p.clone())),
                        _ => None,
                    };

                    if let Some(e) = reload_event {
                        let _ = sender.send(e);
                    }
                }
                Err(e) => {
                    let _ = sender.send(HotReloadEvent::Error(e.to_string()));
                }
            })
            .map_err(to_notify8)?;

        Ok(Self {
            watcher: Some(watcher),
            receiver: rx,
            watched_paths: Vec::new(),
            last_events: HashMap::new(),
            deferred: HashMap::new(),
            debounce: config.debounce,
            recursive: config.recursive,
        })
    }

    fn watcher_mut(&mut self) -> &mut notify::RecommendedWatcher {
        self.watcher
            .as_mut()
            .expect("the watcher is only taken when HotReload is dropped")
    }

    /// Watch a file or directory for changes
    ///
    /// Directories are watched recursively unless the watcher was created with
    /// [`HotReloadConfig::recursive`] set to `false`. Files are watched on
    /// their own.
    ///
    /// # Security
    ///
    /// This function validates paths to prevent path traversal attacks.
    /// Paths attempting to escape the current directory will be rejected.
    ///
    /// # Errors
    ///
    /// Every error is a `notify::Error` of notify 8.
    ///
    /// A path that fails validation is rejected before it is watched, with
    /// kind `ErrorKind::Io` holding a [`std::io::ErrorKind::PermissionDenied`]
    /// error whose message starts with `Path validation failed:`. That is the
    /// case when:
    /// - The path contains a null byte
    /// - The path exists and resolves (after `..` and symlinks) outside the
    ///   current directory, e.g. `/etc/passwd` or `../../../etc/passwd`
    /// - The path does not exist, and its parent exists but resolves outside
    ///   the current directory or cannot be resolved
    /// - The current directory cannot be read
    ///
    /// A missing path whose parent is missing too passes validation.
    ///
    /// Otherwise the watcher's own error is returned, for example:
    /// - `ErrorKind::PathNotFound` if the path doesn't exist
    /// - `ErrorKind::Io` if the path cannot be watched (e.g. insufficient
    ///   permissions)
    /// - `ErrorKind::MaxFilesWatch` if the watcher limit has been reached
    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<(), notify8::Error> {
        let path = path.as_ref().to_path_buf();

        // Validate path to prevent traversal attacks
        validate_path(&path).map_err(|e| {
            notify8::Error::new(notify8::ErrorKind::Io(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("Path validation failed: {}", e),
            )))
        })?;

        let mode = if path.is_dir() && self.recursive {
            RecursiveMode::Recursive
        } else {
            RecursiveMode::NonRecursive
        };

        self.watcher_mut().watch(&path, mode).map_err(to_notify8)?;
        self.watched_paths.push(path);
        Ok(())
    }

    /// Unwatch a previously watched path
    ///
    /// # Errors
    ///
    /// Returns `notify::Error` (of notify 8) if the path was not being watched.
    pub fn unwatch(&mut self, path: impl AsRef<Path>) -> Result<(), notify8::Error> {
        let path = path.as_ref();
        self.watcher_mut().unwatch(path).map_err(to_notify8)?;
        self.watched_paths.retain(|p| p != path);
        Ok(())
    }

    /// Get watched paths
    pub fn watched_paths(&self) -> &[PathBuf] {
        &self.watched_paths
    }

    /// Poll for events (non-blocking)
    ///
    /// Events are debounced per kind and path: a repeat inside the debounce
    /// window is held back and returned once the window has passed, so the
    /// last change is always reported.
    pub fn poll(&mut self) -> Option<HotReloadEvent> {
        let now = Instant::now();

        // A held-back repeat whose window has passed comes first.
        let due = self
            .deferred
            .keys()
            .find(|key| {
                self.last_events
                    .get(*key)
                    .is_none_or(|&last| now.duration_since(last) >= self.debounce)
            })
            .cloned();
        if let Some(key) = due {
            let event = self.deferred.remove(&key)?;
            self.last_events.insert(key, now);
            return Some(event);
        }

        let event = self.receiver.try_recv().ok()?;
        let event_key = debounce_key(&event);
        if let Some(&last) = self.last_events.get(&event_key) {
            if now.duration_since(last) < self.debounce {
                self.deferred.insert(event_key, event);
                return None; // Debounced: held back until the window has passed
            }
        }
        self.deferred.remove(&event_key);
        self.last_events.insert(event_key, now);
        Some(event)
    }

    /// Wait for next event (blocking)
    pub fn wait(&mut self) -> Option<HotReloadEvent> {
        match self.receiver.recv() {
            Ok(event) => {
                self.last_events
                    .insert(debounce_key(&event), Instant::now());
                Some(event)
            }
            Err(_) => None,
        }
    }

    /// Wait for next event with timeout
    pub fn wait_timeout(&mut self, timeout: Duration) -> Option<HotReloadEvent> {
        match self.receiver.recv_timeout(timeout) {
            Ok(event) => {
                self.last_events
                    .insert(debounce_key(&event), Instant::now());
                Some(event)
            }
            Err(_) => None,
        }
    }

    /// Check if any CSS files changed
    pub fn css_changed(&mut self) -> Option<PathBuf> {
        while let Some(event) = self.poll() {
            if let HotReloadEvent::StylesheetChanged(path) = event {
                // Case-insensitive extension check (handles .CSS, .Css, etc.)
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("css"))
                    .unwrap_or(false)
                {
                    return Some(path);
                }
            }
        }
        None
    }
}

/// Builder for hot reload
pub struct HotReloadBuilder {
    config: HotReloadConfig,
    paths: Vec<PathBuf>,
}

impl HotReloadBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            config: HotReloadConfig::default(),
            paths: Vec::new(),
        }
    }

    /// Set debounce duration
    pub fn debounce(mut self, duration: Duration) -> Self {
        self.config.debounce = duration;
        self
    }

    /// Add a path to watch
    pub fn watch(mut self, path: impl AsRef<Path>) -> Self {
        self.paths.push(path.as_ref().to_path_buf());
        self
    }

    /// Build the hot reload watcher
    ///
    /// # Errors
    ///
    /// Returns `notify::Error` (of notify 8) if:
    /// - The watcher cannot be created
    /// - Any of the configured paths cannot be watched
    pub fn build(self) -> Result<HotReload, notify8::Error> {
        let mut hr = HotReload::with_config(self.config)?;
        for path in self.paths {
            hr.watch(&path)?;
        }
        Ok(hr)
    }
}

/// Debounce key of an event: its kind and path, or for an error its message,
/// so only repeats of the same event debounce each other
fn debounce_key(event: &HotReloadEvent) -> String {
    match event {
        HotReloadEvent::StylesheetChanged(p) => format!("changed:{}", p.display()),
        HotReloadEvent::FileCreated(p) => format!("created:{}", p.display()),
        HotReloadEvent::FileDeleted(p) => format!("deleted:{}", p.display()),
        HotReloadEvent::Error(message) => format!("error:{message}"),
    }
}

impl Default for HotReloadBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper function to create a hot reload watcher
pub fn hot_reload() -> HotReloadBuilder {
    HotReloadBuilder::new()
}
// KEEP HERE - Private implementation tests (accesses private fields)

impl Drop for HotReload {
    fn drop(&mut self) {
        let Some(watcher) = self.watcher.take() else {
            return;
        };
        // Stop the watcher off this thread (see the type's docs). Should the
        // thread not start, it stops here as it always did.
        let _ = std::thread::Builder::new()
            .name("revue-hot-reload-stop".into())
            .spawn(move || drop(watcher));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A watcher whose events come from the returned sender
    fn with_test_channel() -> (HotReload, std::sync::mpsc::Sender<HotReloadEvent>) {
        let mut hr = HotReload::with_config(HotReloadConfig {
            debounce: Duration::from_secs(60),
            recursive: false,
        })
        .unwrap();
        let (tx, rx) = channel();
        hr.receiver = rx;
        (hr, tx)
    }

    #[test]
    fn test_poll_does_not_debounce_different_errors() {
        let (mut hr, tx) = with_test_channel();
        tx.send(HotReloadEvent::Error("first".into())).unwrap();
        tx.send(HotReloadEvent::Error("second".into())).unwrap();

        assert!(matches!(hr.poll(), Some(HotReloadEvent::Error(m)) if m == "first"));
        assert!(matches!(hr.poll(), Some(HotReloadEvent::Error(m)) if m == "second"));
    }

    #[test]
    fn test_poll_defers_a_repeat_until_the_window_has_passed() {
        let mut hr = HotReload::with_config(HotReloadConfig {
            debounce: Duration::from_millis(50),
            recursive: false,
        })
        .unwrap();
        let (tx, rx) = channel();
        hr.receiver = rx;
        tx.send(HotReloadEvent::StylesheetChanged("a.css".into()))
            .unwrap();
        tx.send(HotReloadEvent::StylesheetChanged("a.css".into()))
            .unwrap();

        assert!(hr.poll().is_some());
        // The second save is inside the window: held back, not lost.
        assert!(hr.poll().is_none());
        std::thread::sleep(Duration::from_millis(80));
        assert!(matches!(
            hr.poll(),
            Some(HotReloadEvent::StylesheetChanged(p)) if p == Path::new("a.css")
        ));
        assert!(hr.poll().is_none());
    }

    #[test]
    fn test_poll_debounces_a_repeated_error() {
        let (mut hr, tx) = with_test_channel();
        tx.send(HotReloadEvent::Error("same".into())).unwrap();
        tx.send(HotReloadEvent::Error("same".into())).unwrap();

        assert!(hr.poll().is_some());
        assert!(hr.poll().is_none());
    }

    #[test]
    fn test_wait_records_the_same_key_poll_checks() {
        let (mut hr, tx) = with_test_channel();
        tx.send(HotReloadEvent::Error("e".into())).unwrap();
        tx.send(HotReloadEvent::Error("e".into())).unwrap();
        tx.send(HotReloadEvent::FileCreated("a.css".into()))
            .unwrap();
        tx.send(HotReloadEvent::FileCreated("a.css".into()))
            .unwrap();

        assert!(hr.wait().is_some());
        assert!(hr.poll().is_none());
        assert!(hr.wait_timeout(Duration::from_secs(1)).is_some());
        assert!(hr.poll().is_none());
    }

    #[test]
    fn test_hot_reload_new() {
        let hr = HotReload::new();
        assert!(hr.is_ok());
    }

    #[test]
    fn test_hot_reload_with_config() {
        let config = HotReloadConfig {
            debounce: Duration::from_millis(50),
            recursive: false,
        };
        let hr = HotReload::with_config(config);
        assert!(hr.is_ok());
        let hr = hr.unwrap();
        assert_eq!(hr.debounce, Duration::from_millis(50));
    }

    #[test]
    fn test_hot_reload_config_default() {
        let config = HotReloadConfig::default();
        assert_eq!(config.debounce, Duration::from_millis(100));
        assert!(config.recursive);
    }

    #[test]
    fn test_hot_reload_builder_new() {
        let builder = HotReloadBuilder::new();
        assert!(builder.paths.is_empty());
        assert_eq!(builder.config.debounce, Duration::from_millis(100));
    }

    #[test]
    fn test_hot_reload_builder_default() {
        let builder = HotReloadBuilder::default();
        assert!(builder.paths.is_empty());
        assert_eq!(builder.config.debounce, Duration::from_millis(100));
    }

    #[test]
    fn test_hot_reload_builder_debounce() {
        let builder = HotReloadBuilder::new().debounce(Duration::from_millis(200));
        assert_eq!(builder.config.debounce, Duration::from_millis(200));
    }

    #[test]
    fn test_hot_reload_builder_watch() {
        let builder = HotReloadBuilder::new().watch("src").watch("tests");
        assert_eq!(builder.paths.len(), 2);
    }

    #[test]
    fn test_hot_reload_builder_build() {
        let hr = HotReloadBuilder::new()
            .debounce(Duration::from_millis(75))
            .watch(".")
            .build();
        assert!(hr.is_ok());
        let hr = hr.unwrap();
        assert_eq!(hr.debounce, Duration::from_millis(75));
        assert_eq!(hr.watched_paths().len(), 1);
    }

    #[test]
    fn test_hot_reload_watch_current_dir() {
        let mut hr = HotReload::new().unwrap();
        // Watch current directory (always exists)
        let result = hr.watch(".");
        assert!(result.is_ok());
        assert_eq!(hr.watched_paths().len(), 1);
    }

    #[test]
    fn test_hot_reload_watch_multiple_paths() {
        let mut hr = HotReload::new().unwrap();
        let _ = hr.watch(".");
        let _ = hr.watch("src");
        // Both should be tracked
        assert_eq!(hr.watched_paths().len(), 2);
    }

    #[test]
    fn test_hot_reload_unwatch() {
        let mut hr = HotReload::new().unwrap();
        let _ = hr.watch(".");
        assert_eq!(hr.watched_paths().len(), 1);
        let result = hr.unwatch(".");
        assert!(result.is_ok());
        assert!(hr.watched_paths().is_empty());
    }

    #[test]
    fn test_hot_reload_poll_empty() {
        let mut hr = HotReload::new().unwrap();
        assert!(hr.poll().is_none());
    }

    #[test]
    fn test_hot_reload_wait_timeout_empty() {
        let mut hr = HotReload::new().unwrap();
        let event = hr.wait_timeout(Duration::from_millis(1));
        assert!(event.is_none());
    }

    #[test]
    fn test_hot_reload_css_changed_empty() {
        let mut hr = HotReload::new().unwrap();
        let changed = hr.css_changed();
        assert!(changed.is_none());
    }

    #[test]
    fn test_hot_reload_helper() {
        let builder = hot_reload().debounce(Duration::from_millis(50));
        assert_eq!(builder.config.debounce, Duration::from_millis(50));
    }

    #[test]
    fn test_hot_reload_event_stylesheet_changed() {
        let event = HotReloadEvent::StylesheetChanged(PathBuf::from("test.css"));
        let debug = format!("{:?}", event);
        assert!(debug.contains("StylesheetChanged"));
        assert!(debug.contains("test.css"));
    }

    #[test]
    fn test_hot_reload_event_file_created() {
        let event = HotReloadEvent::FileCreated(PathBuf::from("new.css"));
        let debug = format!("{:?}", event);
        assert!(debug.contains("FileCreated"));
        assert!(debug.contains("new.css"));
    }

    #[test]
    fn test_hot_reload_event_file_deleted() {
        let event = HotReloadEvent::FileDeleted(PathBuf::from("deleted.css"));
        let debug = format!("{:?}", event);
        assert!(debug.contains("FileDeleted"));
        assert!(debug.contains("deleted.css"));
    }

    #[test]
    fn test_hot_reload_event_error() {
        let event = HotReloadEvent::Error("test error".to_string());
        let debug = format!("{:?}", event);
        assert!(debug.contains("Error"));
        assert!(debug.contains("test error"));
    }

    #[test]
    fn test_hot_reload_event_clone() {
        let event = HotReloadEvent::StylesheetChanged(PathBuf::from("style.css"));
        let cloned = event.clone();
        match cloned {
            HotReloadEvent::StylesheetChanged(path) => {
                assert_eq!(path, PathBuf::from("style.css"));
            }
            _ => panic!("Expected StylesheetChanged"),
        }
    }

    #[test]
    fn test_hot_reload_watched_paths_empty() {
        let hr = HotReload::new().unwrap();
        assert!(hr.watched_paths().is_empty());
    }

    #[test]
    fn test_hot_reload_builder_chaining() {
        let builder = HotReloadBuilder::new()
            .debounce(Duration::from_millis(150))
            .watch("src")
            .watch("tests")
            .watch("examples");

        assert_eq!(builder.config.debounce, Duration::from_millis(150));
        assert_eq!(builder.paths.len(), 3);
    }

    // Security tests for path validation
    #[test]
    fn test_hot_reload_watch_null_byte_rejected() {
        let mut hr = HotReload::new().unwrap();
        // Path with null byte should be rejected
        let result = hr.watch("test\x00file");
        assert!(result.is_err());
    }

    #[test]
    fn test_hot_reload_watch_path_traversal_rejected() {
        let mut hr = HotReload::new().unwrap();
        // Attempt to escape current directory should be rejected
        let result = hr.watch("../../../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_hot_reload_watch_absolute_path_outside_rejected() {
        let mut hr = HotReload::new().unwrap();
        // Absolute path outside project should be rejected
        let result = hr.watch("/etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_hot_reload_watch_relative_path_accepted() {
        let mut hr = HotReload::new().unwrap();
        // Valid relative path within project should be accepted
        let result = hr.watch("src");
        // Only check if src exists, otherwise we expect an error from the watcher
        if std::path::Path::new("src").exists() {
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_hot_reload_watch_current_dir_accepted() {
        let mut hr = HotReload::new().unwrap();
        // Current directory should always be accepted
        let result = hr.watch(".");
        assert!(result.is_ok());
    }
}
