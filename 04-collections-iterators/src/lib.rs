//! # Track 04 — Standard Collections, Closures & Zero-Cost Iterators
//!
//! Covers `Vec<T>` capacity/reallocation internals, `HashMap` Entry API,
//! `BTreeMap` ordered ranges, `VecDeque` ring buffers, `BinaryHeap`,
//! closure capture traits (`Fn`/`FnMut`/`FnOnce`), and custom `Iterator` adapters.
//!
//! Run tests with:
//! ```bash
//! cargo test -p collections-iterators
//! ```

pub mod closures;
pub mod iterators;
pub mod maps_queues;
pub mod vectors;
