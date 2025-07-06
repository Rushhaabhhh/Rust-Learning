# Track 09 — Declarative Macros, Safe `unsafe` & Zero-Copy Systems

Learn how Rust builds zero-overhead DSLs, isolates `unsafe` behind sound safe wrappers, aligns `#[repr(C)]` FFI layouts, and parses binary network protocols with zero heap allocations.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/macros.rs`](src/macros.rs) | `hash_map!`, compile-time `count_exprs!`, `define_id_type!` code-gen macro |
| [`src/unsafe_ffi.rs`](src/unsafe_ffi.rs) | Safe `my_split_at_mut` with `// SAFETY:` proof, `#[repr(C)]` ABI layout |
| [`src/zero_copy.rs`](src/zero_copy.rs) | Big-endian binary protocol `parse_frame` borrowing slices directly from the wire buffer |

## Study Resources

- **Read:** [The Rustonomicon](https://doc.rust-lang.org/nomicon/) & [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Declarative Macros*

## Run Tests

```bash
cargo test -p systems-unsafe-macros
```
