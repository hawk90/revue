//! `a11y::backend::global`: the process-wide backend
//!
//! These share one backend with the rest of the binary, so every test is
//! `#[serial]`.

use revue::a11y::{announce_to_screen_reader, get_backend, init_backend, BackendType};
use revue::utils::accessibility::Priority;
use serial_test::serial;

// Backend initialization tests

#[test]
#[serial]
fn test_get_backend_auto_initializes() {
    // Checks only that this does not panic
    let backend = get_backend();
    let _ = backend;
}

#[test]
#[serial]
fn test_init_backend_with_auto() {
    let backend = init_backend(BackendType::Auto);
    let _ = backend;
}

#[test]
#[serial]
fn test_init_backend_with_logging() {
    let backend = init_backend(BackendType::Logging);
    let _ = backend;
}

#[test]
#[serial]
fn test_init_backend_with_none() {
    let backend = init_backend(BackendType::None);
    let _ = backend;
}

#[test]
#[serial]
fn test_get_backend_returns_same_instance() {
    let backend1 = get_backend();
    let backend2 = get_backend();
    assert_eq!(std::ptr::from_ref(backend1), std::ptr::from_ref(backend2));
}

#[test]
#[serial]
fn test_init_backend_returns_same_instance() {
    let backend1 = init_backend(BackendType::None);
    let backend2 = get_backend(); // get_backend should return the same instance
    assert_eq!(std::ptr::from_ref(backend1), std::ptr::from_ref(backend2));
}

// Announcement tests

#[test]
#[serial]
fn test_announce_to_screen_reader_wrapper() {
    // Should not panic
    announce_to_screen_reader("Test message", Priority::Polite);
}

#[test]
#[serial]
fn test_announce_with_assertive_priority() {
    announce_to_screen_reader("Important message", Priority::Assertive);
}

#[test]
#[serial]
fn test_announce_with_polite_priority() {
    announce_to_screen_reader("Polite message", Priority::Polite);
}

#[test]
#[serial]
fn test_multiple_announces() {
    announce_to_screen_reader("Message 1", Priority::Polite);
    announce_to_screen_reader("Message 2", Priority::Polite);
    announce_to_screen_reader("Message 3", Priority::Polite);
}

// `set_backend` succeeds only once per process, so its result here depends on
// test order: see `test_set_backend` in mod.rs
