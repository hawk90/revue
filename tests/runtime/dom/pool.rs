//! The pools behind `revue::dom`: what they hand out, what they keep and
//! what they count

use revue::dom::{
    buffer_pool, object_pool, string_pool, vec_pool, BufferPool, PoolStats, SyncObjectPool,
    SyncStringPool, VecPool, WidgetKey,
};
use revue::prelude::Buffer;

fn symbol_at(buf: &Buffer, x: u16, y: u16) -> char {
    buf.get(x, y).map(|cell| cell.symbol).unwrap_or('?')
}

#[test]
fn a_reused_buffer_comes_back_blank_whatever_size_it_had() {
    let pool = BufferPool::new();

    let mut same = pool.acquire(10, 2);
    same.put_str(0, 0, "old");
    pool.release(same);
    assert_eq!(symbol_at(&pool.acquire(10, 2), 0, 0), ' ');

    // A bigger buffer cut down to the size asked for
    let mut bigger = Buffer::new(20, 4);
    bigger.put_str(0, 0, "old");
    pool.release(bigger);
    let reused = pool.acquire(10, 2);
    assert_eq!(pool.stats().hits, 2);
    assert_eq!((reused.width(), reused.height()), (10, 2));
    assert_eq!(symbol_at(&reused, 0, 0), ' ');
}

#[test]
fn a_buffer_pool_counts_each_acquire_and_release() {
    let pool = buffer_pool();
    let first = pool.acquire(4, 2);
    let second = pool.acquire(4, 2);
    pool.release(first);
    pool.release(second);
    pool.acquire(4, 2);

    let stats = pool.stats();
    assert_eq!(
        (stats.acquires, stats.hits, stats.misses, stats.releases),
        (3, 1, 2, 2)
    );
    assert_eq!(pool.total_buffered(), 1);
}

#[test]
fn a_pooled_buffer_is_reused_only_when_it_is_big_enough_both_ways() {
    let pool = BufferPool::new();
    // Wide enough but too short, then tall enough but too narrow
    pool.release(Buffer::new(20, 1));
    pool.release(Buffer::new(1, 20));
    let fresh = pool.acquire(10, 2);
    assert_eq!((fresh.width(), fresh.height()), (10, 2));
    assert_eq!((pool.stats().hits, pool.stats().misses), (0, 1));
    assert_eq!(pool.total_buffered(), 2);
}

#[test]
fn a_full_size_slot_discards_the_buffer_and_clear_empties_the_pool() {
    let pool = BufferPool::with_capacity(2);
    for _ in 0..3 {
        pool.release(Buffer::new(4, 2));
    }
    assert_eq!(pool.total_buffered(), 2);
    assert_eq!(pool.stats().discards, 1);

    pool.clear();
    assert_eq!(pool.total_buffered(), 0);
    pool.acquire(4, 2);
    assert_eq!(pool.stats().misses, 1);
}

#[test]
fn a_vec_pool_makes_new_vectors_with_the_capacity_it_was_given() {
    let pool = vec_pool::<u8>(32);
    assert!(pool.acquire().capacity() >= 32);
}

#[test]
fn a_widget_key_displays_as_its_number_or_its_text() {
    assert_eq!(WidgetKey::from(42u64).to_string(), "42");
    assert_eq!(WidgetKey::from("row-7").to_string(), "row-7");
}

/// Acquires, hits, misses, releases and discards
fn counts(stats: PoolStats) -> (usize, usize, usize, usize, usize) {
    (
        stats.acquires,
        stats.hits,
        stats.misses,
        stats.releases,
        stats.discards,
    )
}

#[test]
fn an_object_pool_keeps_up_to_its_capacity_and_counts_the_rest_as_discards() {
    let pool = object_pool(|| 0u32);
    let pool_of_two = revue::dom::ObjectPool::with_capacity(|| 0u32, 2);
    for _ in 0..3 {
        pool_of_two.release(7);
    }
    assert_eq!(pool_of_two.size(), 2);
    assert_eq!(pool_of_two.acquire(), 7);
    assert_eq!(counts(pool_of_two.stats()), (1, 1, 0, 3, 1));

    pool_of_two.clear();
    assert_eq!(pool_of_two.size(), 0);
    assert_eq!(pool.acquire(), 0);
}

#[test]
fn a_sync_object_pool_counts_like_the_plain_one() {
    let pool = SyncObjectPool::with_capacity(|| 0u32, 2);
    pool.acquire();
    for _ in 0..3 {
        pool.release(7);
    }
    assert_eq!(pool.acquire(), 7);
    assert_eq!(counts(pool.stats()), (2, 1, 1, 3, 1));
}

#[test]
fn a_string_pool_hands_out_one_copy_per_string() {
    let pool = string_pool();
    assert!(pool.is_empty());
    let first = pool.intern("button");
    let again = pool.intern(String::from("button"));
    assert!(std::sync::Arc::ptr_eq(&first, &again));
    assert!(pool.contains("button"));
    assert!(!pool.contains("label"));
    assert!(!pool.is_empty());
    assert_eq!(pool.len(), 1);
    assert_eq!(counts(pool.stats()), (2, 1, 1, 0, 0));

    // A different string is a copy of its own
    let other = pool.intern("label");
    assert!(!std::sync::Arc::ptr_eq(&first, &other));
    assert_eq!(&*other, "label");
    assert_eq!(pool.len(), 2);
    assert_eq!(counts(pool.stats()), (3, 1, 2, 0, 0));

    pool.clear();
    assert!(pool.is_empty());
    assert!(!pool.contains("button"));
}

#[test]
fn a_sync_string_pool_hands_out_one_copy_per_string() {
    let pool = SyncStringPool::new();
    let first = pool.intern("button");
    let again = pool.intern("button");
    assert!(std::sync::Arc::ptr_eq(&first, &again));
    pool.intern("label");
    assert_eq!(counts(pool.stats()), (3, 1, 2, 0, 0));
}

#[test]
fn a_vec_pool_reuses_emptied_vectors_up_to_its_capacity() {
    let pool = VecPool::with_max_size(4, 2);
    let mut used = pool.acquire();
    used.push(1u8);
    pool.release(used);
    pool.release(vec![2]);
    pool.release(vec![3]);
    // Released vectors come back empty
    assert!(pool.acquire().is_empty());
    assert_eq!(counts(pool.stats()), (2, 1, 1, 3, 1));

    pool.clear();
    pool.acquire();
    assert_eq!(pool.stats().misses, 2);
}

#[test]
fn a_prewarmed_vec_pool_has_exactly_that_many_up_to_its_capacity() {
    let pool = VecPool::<u8>::with_max_size(4, 8);
    pool.prewarm(3);
    for _ in 0..4 {
        pool.acquire();
    }
    assert_eq!((pool.stats().hits, pool.stats().misses), (3, 1));

    let small = VecPool::<u8>::with_max_size(4, 2);
    small.prewarm(5);
    for _ in 0..3 {
        small.acquire();
    }
    assert_eq!((small.stats().hits, small.stats().misses), (2, 1));
}

#[test]
fn an_emptied_size_slot_falls_through_to_a_new_buffer() {
    let pool = BufferPool::new();
    pool.release(Buffer::new(4, 2));
    pool.release(Buffer::new(8, 4));
    pool.acquire(4, 2);
    pool.acquire(4, 2);
    // Both slots are there but empty now
    pool.acquire(4, 2);
    assert_eq!((pool.stats().hits, pool.stats().misses), (2, 1));
}

#[test]
fn a_pool_nobody_asked_has_a_hit_rate_of_zero() {
    assert_eq!(BufferPool::new().stats().hit_rate(), 0.0);
    let pool = BufferPool::new();
    pool.release(Buffer::new(4, 2));
    pool.acquire(4, 2);
    pool.acquire(4, 2);
    assert_eq!(pool.stats().hit_rate(), 0.5);
}
