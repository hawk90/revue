//! Self-Referential Update tests

use revue::reactive::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn test_signal_self_update() {
    // `update` hands out the value, so the closure need not read the signal
    let counter = signal(0);

    counter.update(|val| {
        *val += 1;
    });
    assert_eq!(counter.get(), 1);

    counter.update(|val| {
        *val *= 2;
    });
    assert_eq!(counter.get(), 2);

    // Reading first and then setting works too
    let current = counter.get();
    counter.set(current + 10);
    assert_eq!(counter.get(), 12);
}

#[test]
fn test_effect_triggered_by_own_write() {
    // An effect that writes to the signal it reads must not loop forever
    let counter = signal(0);
    let limit = signal(5);
    let run_count = Arc::new(AtomicUsize::new(0));

    let rc = run_count.clone();
    let c = counter.clone();
    let l = limit.clone();

    let _effect = effect(move || {
        rc.fetch_add(1, Ordering::SeqCst);

        // Fail instead of looping forever
        if rc.load(Ordering::SeqCst) > 100 {
            panic!("Infinite loop detected!");
        }

        let current = c.get();
        let max = l.get();

        // At the limit it writes nothing, so nothing triggers it again
        if current < max {
            c.set(current + 1);
        }
    });

    // That the counter ends at 5 is not asserted, only that the effect settles
    assert!(
        run_count.load(Ordering::SeqCst) < 100,
        "Should not run 100+ times"
    );
}
