//! # Track 09 — Declarative Macros, Safe `unsafe` Abstractions & Zero-Copy Parsing
//!
//! Covers hygienic `macro_rules!` DSLs, the 5 `unsafe` superpowers wrapped behind
//! safe APIs with `// SAFETY:` proofs, `#[repr(C)]` FFI layout, and a zero-copy
//! binary frame parser.

pub mod macros;
pub mod unsafe_ffi;
pub mod zero_copy;
