//! Edge Case: Empty Dependencies tests

use revue::reactive::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn test_effect_with_no_dependencies() {
    let run_count = Arc::new(AtomicUsize::new(0));
    let rc = run_count.clone();

    let _effect = effect(move || {
        rc.fetch_add(1, Ordering::SeqCst);
    });

    assert_eq!(run_count.load(Ordering::SeqCst), 1);

    // Nothing can trigger it again
}

#[test]
fn test_computed_with_no_dependencies() {
    let constant = computed(|| 42);

    assert_eq!(constant.get(), 42);
    assert_eq!(constant.get(), 42);

    assert!(!constant.is_dirty());
}
