//! # Track 03 — Algebraic Data Types, Pattern Matching & Error Handling
//!
//! Covers structs, method receivers, the Builder pattern, tagged-union enums
//! with niche layout optimization, `Option`/`Result` combinator pipelines,
//! and custom `std::error::Error` hierarchies with `?` propagation.
//!
//! Run tests with:
//! ```bash
//! cargo test -p types-patterns
//! ```

pub mod custom_errors;
pub mod enums_matching;
pub mod option_result;
pub mod structs_builders;
