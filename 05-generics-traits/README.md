# Track 05 — Generics, Traits, Dispatch & Type-Driven Design

Learn how Rust achieves polymorphism without inheritance, zero-cost generics, vtable fat pointers, ergonomic conversion traits, and compile-time state machines.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/generics_bounds.rs`](src/generics_bounds.rs) | Trait bounds, `where` clauses, associated types vs generics, default methods, blanket impls |
| [`src/dispatch.rs`](src/dispatch.rs) | Static monomorphization vs dynamic `&dyn Trait` / `Box<dyn Trait>`, fat pointer sizes |
| [`src/conversions.rs`](src/conversions.rs) | `From`/`Into`, `TryFrom`, `AsRef<Path>`, zero-allocation `Cow<'a, str>` |
| [`src/newtypes_ops.rs`](src/newtypes_ops.rs) | `std::ops` operator overloading, Newtypes bypassing the Orphan Rule, type-safe units |
| [`src/typestate.rs`](src/typestate.rs) | Compile-time Type-State machine (`Draft -> Authenticated -> Dispatched`) with `PhantomData` |

## Mental Models & Cheatsheets

- [Static vs Dynamic Trait Dispatch (Vtables & Fat Pointers)](../docs/mental-models/traits-dispatch.md)
- [Type Conversion & Borrowing Traits Cheat Sheet](../docs/cheatsheets/types-conversions.md)

## Study Resources

- **Read:** [The Rust Book — Ch. 10 (Generics & Traits)](https://doc.rust-lang.org/book/ch10-00-generics.html) & [Ch. 17 (Trait Objects)](https://doc.rust-lang.org/book/ch17-00-oop.html)
- **Read:** [Rust Design Patterns — Newtype & Type-State](https://rust-unofficial.github.io/patterns/)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Dispatch and Fat Pointers*

## Run Tests

```bash
cargo test -p generics-traits
```
