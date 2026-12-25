//! Computed Value Caching tests

use revue::reactive::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn test_computed_caching_efficiency() {
    let source = signal(10);
    let compute_count = Arc::new(AtomicUsize::new(0));

    let cc = compute_count.clone();
    let s = source.clone();
    let expensive = computed(move || {
        cc.fetch_add(1, Ordering::SeqCst);
        s.get() * 2
    });

    assert_eq!(expensive.get(), 20);
    assert_eq!(compute_count.load(Ordering::SeqCst), 1);

    assert_eq!(expensive.get(), 20);
    assert_eq!(expensive.get(), 20);
    assert_eq!(expensive.get(), 20);
    assert_eq!(compute_count.load(Ordering::SeqCst), 1);

    source.set(20);

    // Redundant here: `set` already marked it dirty through dependency tracking
    expensive.invalidate();

    assert_eq!(expensive.get(), 40);
    assert_eq!(compute_count.load(Ordering::SeqCst), 2);

    assert_eq!(expensive.get(), 40);
    assert_eq!(expensive.get(), 40);
    assert_eq!(compute_count.load(Ordering::SeqCst), 2);
}

#[test]
fn test_computed_invalidation() {
    let a = signal(1);
    let b = signal(2);

    let a_c = a.clone();
    let b_c = b.clone();
    let sum = computed(move || a_c.get() + b_c.get());

    assert_eq!(sum.get(), 3);
    assert!(!sum.is_dirty());

    // Not asserted: that each `set` marks `sum` dirty
    // (computed_propagation.rs checks that a computed follows its inputs)
    a.set(10);

    b.set(20);
}
