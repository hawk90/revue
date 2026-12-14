//! Generic object pools and the RAII guard

use std::cell::RefCell;
use std::sync::Mutex;

use super::PoolStats;
use crate::utils::lock::lock_or_recover;

/// A generic object pool for reusing allocations
///
/// Objects are created with a factory function and returned to the pool
/// when no longer needed.
pub struct ObjectPool<T> {
    /// Factory for creating new objects
    factory: Box<dyn Fn() -> T>,
    /// Pooled objects ready for reuse
    pool: RefCell<Vec<T>>,
    /// Maximum pool size
    max_size: usize,
    /// Statistics
    stats: RefCell<PoolStats>,
}

impl<T> ObjectPool<T> {
    /// Create a new object pool
    pub fn new<F>(factory: F) -> Self
    where
        F: Fn() -> T + 'static,
    {
        Self::with_capacity(factory, 16)
    }

    /// Create a pool with specific capacity
    pub fn with_capacity<F>(factory: F, max_size: usize) -> Self
    where
        F: Fn() -> T + 'static,
    {
        Self {
            factory: Box::new(factory),
            pool: RefCell::new(Vec::with_capacity(max_size)),
            max_size,
            stats: RefCell::new(PoolStats::default()),
        }
    }

    /// Acquire an object from the pool
    pub fn acquire(&self) -> T {
        let reused = self.pool.borrow_mut().pop();
        self.stats
            .borrow_mut()
            .acquire_from(reused, || (self.factory)())
    }

    /// Release an object back to the pool
    pub fn release(&self, obj: T) {
        self.stats
            .borrow_mut()
            .release_into(&mut self.pool.borrow_mut(), self.max_size, obj);
    }

    /// Get current pool size
    pub fn size(&self) -> usize {
        self.pool.borrow().len()
    }

    /// Get pool statistics
    pub fn stats(&self) -> PoolStats {
        self.stats.borrow().clone()
    }

    /// Clear the pool
    pub fn clear(&self) {
        self.pool.borrow_mut().clear();
    }

    /// Pre-warm the pool with objects
    pub fn prewarm(&self, count: usize) {
        let target = count.min(self.max_size);
        let mut pool = self.pool.borrow_mut();
        while pool.len() < target {
            pool.push((self.factory)());
        }
    }
}

/// Thread-safe object pool
pub struct SyncObjectPool<T> {
    /// Factory for creating new objects
    factory: Box<dyn Fn() -> T + Send + Sync>,
    /// Pooled objects
    pool: Mutex<Vec<T>>,
    /// Maximum pool size
    max_size: usize,
    /// Statistics
    stats: Mutex<PoolStats>,
}

impl<T: Send> SyncObjectPool<T> {
    /// Create a new thread-safe pool
    pub fn new<F>(factory: F) -> Self
    where
        F: Fn() -> T + Send + Sync + 'static,
    {
        Self::with_capacity(factory, 16)
    }

    /// Create with specific capacity
    pub fn with_capacity<F>(factory: F, max_size: usize) -> Self
    where
        F: Fn() -> T + Send + Sync + 'static,
    {
        Self {
            factory: Box::new(factory),
            pool: Mutex::new(Vec::with_capacity(max_size)),
            max_size,
            stats: Mutex::new(PoolStats::default()),
        }
    }

    /// Acquire an object
    pub fn acquire(&self) -> T {
        let reused = lock_or_recover(&self.pool).pop();
        lock_or_recover(&self.stats).acquire_from(reused, || (self.factory)())
    }

    /// Release an object
    pub fn release(&self, obj: T) {
        let mut stats = lock_or_recover(&self.stats);
        stats.release_into(&mut lock_or_recover(&self.pool), self.max_size, obj);
    }

    /// Get pool statistics
    pub fn stats(&self) -> PoolStats {
        lock_or_recover(&self.stats).clone()
    }
}

/// RAII guard for pooled objects
///
/// Automatically returns the object to the pool when dropped.
pub struct Pooled<'a, T> {
    /// The pooled object
    value: Option<T>,
    /// Reference to the pool
    pool: &'a ObjectPool<T>,
}

impl<'a, T> Pooled<'a, T> {
    /// Create a new pooled guard
    pub fn new(pool: &'a ObjectPool<T>) -> Self {
        Self {
            value: Some(pool.acquire()),
            pool,
        }
    }

    /// Take the value, preventing automatic release
    pub fn take(mut self) -> T {
        self.value.take().unwrap_or_else(|| {
            panic!("Pooled value already taken - this is a bug in Pooled implementation")
        })
    }
}

impl<T> std::ops::Deref for Pooled<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // value is always Some until take() is called, which consumes self
        self.value.as_ref().unwrap_or_else(|| {
            panic!("Pooled value is None - deref called after take(), this is a bug")
        })
    }
}

impl<T> std::ops::DerefMut for Pooled<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // value is always Some until take() is called, which consumes self
        self.value.as_mut().unwrap_or_else(|| {
            panic!("Pooled value is None - deref_mut called after take(), this is a bug")
        })
    }
}

impl<T> Drop for Pooled<'_, T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            self.pool.release(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_object_pool_prewarm() {
        let pool: ObjectPool<String> = ObjectPool::with_capacity(|| String::with_capacity(32), 10);
        pool.prewarm(5);

        assert_eq!(pool.size(), 5);
        // Pre-warming is not an acquire or a release
        assert_eq!(pool.stats().acquires, 0);

        // Acquiring uses a pre-warmed object: a hit, not a miss
        let s = pool.acquire();
        assert!(s.capacity() >= 32);
        assert_eq!(pool.size(), 4);
        assert_eq!((pool.stats().hits, pool.stats().misses), (1, 0));

        // Topping up stops at the capacity
        pool.prewarm(50);
        assert_eq!(pool.size(), 10);
    }

    #[test]
    fn test_pooled_guard() {
        let pool: ObjectPool<String> = ObjectPool::new(|| String::with_capacity(32));

        {
            let mut s = Pooled::new(&pool);
            s.push_str("hello");
            assert_eq!(&*s, "hello");
        } // Dropped, returned to pool

        assert_eq!(pool.size(), 1);
        assert_eq!(pool.stats().releases, 1);
    }

    #[test]
    fn test_pooled_take() {
        let pool: ObjectPool<String> = ObjectPool::new(|| String::with_capacity(32));

        let s = {
            let mut pooled = Pooled::new(&pool);
            pooled.push_str("hello");
            pooled.take() // Take ownership
        };

        assert_eq!(s, "hello");
        assert_eq!(pool.size(), 0); // Not returned to pool
        assert_eq!(pool.stats().releases, 0);
    }

    #[test]
    fn test_sync_object_pool() {
        use std::thread;

        let pool: Arc<SyncObjectPool<Vec<u8>>> =
            Arc::new(SyncObjectPool::new(|| Vec::with_capacity(64)));

        let handles: Vec<_> = (0..4)
            .map(|_| {
                let pool = pool.clone();
                thread::spawn(move || {
                    for _ in 0..10 {
                        let v = pool.acquire();
                        pool.release(v);
                    }
                })
            })
            .collect();

        for h in handles {
            h.join().unwrap();
        }

        let stats = pool.stats();
        assert_eq!(stats.acquires, 40);
        assert_eq!(stats.releases, 40);
    }
}
