//! Lock-free atomics (`AtomicUsize`, `AtomicBool`), `Acquire`/`Release` memory ordering,
//! and an educational RAII `SpinLock<T>` built from `UnsafeCell` + `AtomicBool`.

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Minimal educational SpinLock (inspired by Mara Bos's *Rust Atomics and Locks*).
/// Demonstrates `Acquire` on lock acquisition and `Release` on drop/unlock!
pub struct SpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: The atomic flag serializes access to the value. T: Send permits
// the next lock holder to access the value on a different thread.
unsafe impl<T: Send> Sync for SpinLock<T> {}

/// Exclusive guard. Sharing a reference to it across threads requires a `Sync` value.
///
/// ```compile_fail,E0277
/// use concurrency::atomics::SpinLock;
/// use std::cell::Cell;
/// fn requires_sync<T: Sync>(_: &T) {}
/// let lock = SpinLock::new(Cell::new(0));
/// requires_sync(&lock.lock());
/// ```
pub struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
    value: PhantomData<&'a mut T>,
}

impl<T> SpinLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    pub fn lock(&self) -> SpinGuard<'_, T> {
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        SpinGuard {
            lock: self,
            value: PhantomData,
        }
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: Holding `SpinGuard` guarantees exclusive access to `self.lock.value`.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: Holding `SpinGuard` guarantees exclusive access to `self.lock.value`.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

/// Relaxed atomic ID counter. IDs are unique until the counter wraps at `usize::MAX`.
pub struct IdGenerator(AtomicUsize);

impl IdGenerator {
    pub const fn new(start: usize) -> Self {
        Self(AtomicUsize::new(start))
    }

    pub fn next_id(&self) -> usize {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn spinlock_serializes_concurrent_mutations_correctly() {
        let lock = Arc::new(SpinLock::new(Vec::<usize>::new()));
        let mut handles = Vec::new();
        for t in 0..4 {
            let l = Arc::clone(&lock);
            handles.push(thread::spawn(move || {
                for i in 0..50 {
                    l.lock().push(t * 100 + i);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(lock.lock().len(), 200);
    }

    #[test]
    fn atomic_id_generator_issues_unique_ids_across_threads() {
        let gen = Arc::new(IdGenerator::new(1));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let g = Arc::clone(&gen);
            handles.push(thread::spawn(move || {
                (0..100).map(|_| g.next_id()).collect::<Vec<_>>()
            }));
        }
        let mut all: Vec<usize> = handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 400);
    }
}
