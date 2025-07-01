//! # Track 08 — Async Rust Internals From Scratch
//!
//! Demystifies `async`/`await` by implementing `Future`, `Poll`, `TimerFuture`,
//! `Waker` (via `std::task::Wake`), and a real waking task-queue executor using
//! ONLY the Rust standard library.

pub mod executor;
pub mod future_timer;
