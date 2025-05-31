//! # Track 05 — Generics, Traits, Dispatch & Type-Driven Design
//!
//! Covers trait bounds, associated types vs generic type parameters, static
//! monomorphization vs dynamic vtable dispatch, standard conversion traits
//! (`From`/`Into`/`AsRef`/`Deref`/`Cow`), operator overloading, newtypes, and
//! compile-time Type-State machines.
//!
//! Run tests with:
//! ```bash
//! cargo test -p generics-traits
//! ```

pub mod conversions;
pub mod dispatch;
pub mod generics_bounds;
pub mod newtypes_ops;
pub mod typestate;
