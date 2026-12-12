//! The pools behind `revue::dom`: what they hand out, what they keep and
//! what they count

use revue::dom::{buffer_pool, vec_pool, BufferPool, WidgetKey};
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
