//! # Track 02 — Ownership, Borrowing, Slices & Lifetimes
//!
//! Covers Rust's core memory model: move semantics, `Copy` vs `Clone`,
//! deterministic LIFO `Drop` order, `std::mem::take`/`replace`, NLL borrowing,
//! UTF-8 string slices, and explicit lifetime annotations.
//!
//! Run tests with:
//! ```bash
//! cargo test -p ownership-memory
//! ```

pub mod borrowing;
pub mod lifetimes;
pub mod ownership;
pub mod slices_strings;
