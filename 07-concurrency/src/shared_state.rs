//! Shared state with `Arc<Mutex<T>>`, `Arc<RwLock<T>>`, RAII lock guards,
//! and deadlock avoidance via consistent lock-ID ordering.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

/// Bank account with a globally unique `id` so two-account transfers always lock
/// in deterministic ascending `id` order — making AB-BA deadlocks impossible!
pub struct LockedAccount {
    pub id: u64,
    balance: Mutex<u64>,
}

impl LockedAccount {
    pub fn new(id: u64, initial: u64) -> Self {
        Self {
            id,
            balance: Mutex::new(initial),
        }
    }

    pub fn balance(&self) -> u64 {
        *self.balance.lock().expect("account mutex poisoned")
    }
}

/// Deadlock-free transfer between two accounts using strict lock-ordering (`min_id` first).
pub fn transfer(from: &LockedAccount, to: &LockedAccount, amount: u64) -> Result<(), &'static str> {
    if std::ptr::eq(from, to) {
        return Ok(());
    }
    if from.id == to.id {
        return Err("distinct accounts share an id");
    }
    let (first, second) = if from.id < to.id {
        (from, to)
    } else {
        (to, from)
    };

    let mut g1 = first.balance.lock().expect("lock poisoned");
    let mut g2 = second.balance.lock().expect("lock poisoned");

    let (src, dst) = if from.id < to.id {
        (&mut *g1, &mut *g2)
    } else {
        (&mut *g2, &mut *g1)
    };

    if *src < amount {
        return Err("insufficient funds");
    }
    let new_destination = dst
        .checked_add(amount)
        .ok_or("destination balance overflow")?;
    *src -= amount;
    *dst = new_destination;
    Ok(())
}

/// Read-heavy concurrent cache backed by `Arc<RwLock<HashMap<K, V>>>`.
#[derive(Clone, Default)]
pub struct ConcurrentConfig {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl ConcurrentConfig {
    pub fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        self.inner
            .write()
            .expect("rwlock poisoned")
            .insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.inner
            .read()
            .expect("rwlock poisoned")
            .get(key)
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn ordered_locking_prevents_abba_deadlock_under_contention() {
        let a = Arc::new(LockedAccount::new(1, 10_000));
        let b = Arc::new(LockedAccount::new(2, 10_000));

        let mut handles = Vec::new();
        for i in 0..8 {
            let a_ref = Arc::clone(&a);
            let b_ref = Arc::clone(&b);
            handles.push(thread::spawn(move || {
                for _ in 0..200 {
                    if i % 2 == 0 {
                        transfer(&a_ref, &b_ref, 1).unwrap();
                    } else {
                        transfer(&b_ref, &a_ref, 1).unwrap();
                    }
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(a.balance() + b.balance(), 20_000);
        assert_eq!(a.balance(), 10_000);
    }

    #[test]
    fn failed_transfer_leaves_both_balances_unchanged() {
        let from = LockedAccount::new(1, 5);
        let full = LockedAccount::new(2, u64::MAX);
        assert_eq!(
            transfer(&from, &full, 1),
            Err("destination balance overflow")
        );
        assert_eq!(from.balance(), 5);
        assert_eq!(full.balance(), u64::MAX);
        let duplicate = LockedAccount::new(1, 9);
        assert_eq!(
            transfer(&from, &duplicate, 1),
            Err("distinct accounts share an id")
        );
        assert_eq!(duplicate.balance(), 9);
    }

    #[test]
    fn rwlock_allows_concurrent_readers_and_consistent_writes() {
        let cfg = ConcurrentConfig::default();
        cfg.set("mode", "production");

        let mut readers = Vec::new();
        for _ in 0..4 {
            let c = cfg.clone();
            readers.push(thread::spawn(move || c.get("mode")));
        }
        for h in readers {
            assert_eq!(h.join().unwrap().as_deref(), Some("production"));
        }
    }
}
