//! # Track 07 — Fearless Concurrency, Shared State & Atomics
//!
//! Covers OS threads, `std::thread::scope` borrowing without `Arc`, `mpsc` channels,
//! `Arc<Mutex<T>>` / `Arc<RwLock<T>>`, deadlock-free lock ordering, lock-free atomics
//! with `Acquire`/`Release` synchronization, and a reusable work-queue `ThreadPool`.

pub mod atomics;
pub mod channels;
pub mod shared_state;
pub mod thread_pool;
pub mod threads;
