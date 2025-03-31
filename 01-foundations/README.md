# Track 01 — Core Rust Foundations

This crate builds rock-solid command of Rust's core syntax, scalar and compound types, explicit integer overflow semantics, expression-oriented control flow, and module privacy boundaries.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/variables.rs`](src/variables.rs) | Immutability by default, `mut`, shadowing (including type change), `const` vs `static`, 4-byte Unicode `char`, ZST `()` |
| [`src/compound_types.rs`](src/compound_types.rs) | Heterogeneous tuples, stack arrays `[T; N]`, safe `.get()`, `checked_*` / `saturating_*` / `wrapping_*` / `overflowing_*` |
| [`src/control_flow.rs`](src/control_flow.rs) | Expression-oriented `if`, value-returning `loop`, loop labels (`'rows:`), `..` vs `..=`, `match` ranges & guards |
| [`src/modules_visibility.rs`](src/modules_visibility.rs) | Expressions vs statements, Never type (`!`), `pub`, `pub(crate)`, `pub(super)`, `pub use` facade re-exports |
| [`tests/exercises.rs`](tests/exercises.rs) | Integration tests + practical Rust Book Ch. 3 exercises (temp converter, checked Fibonacci, FizzBuzz, prime sieve) |

---

## Mental Model: Module Privacy Boundary

```mermaid
flowchart TD
    CRATE["Crate Root (lib.rs)"]
    CRATE --> MOD["pub mod banking"]
    MOD --> PUB["pub struct Account\n(fields private by default!)"]
    MOD --> CRATE_VIS["pub(crate) const MIN_INITIAL_DEPOSIT\n(visible anywhere inside this crate)"]
    MOD --> CHILD["mod audit (private child)"]
    CHILD --> SUPER_VIS["pub(super) fn format_summary\n(visible to banking only; CAN read private Account fields)"]
```

- **Rule of thumb:** Privacy faces *outward*. Child modules can always read their parent's private items (which is why inline `#[cfg(test)] mod tests` can unit-test private functions!).

---

## Overflow Strategy Cheat Sheet

| Method | On Overflow | Use When |
| --- | --- | --- |
| `checked_add` / `checked_mul` | Returns `None` | Financial calculations, allocation sizes, user input |
| `saturating_add` / `saturating_sub` | Clamps to `MIN` / `MAX` | Counters, audio/pixel channels, retry caps |
| `wrapping_add` / `wrapping_sub` | Wraps mod $2^N$ | Hash functions, ring-buffer indices, checksums |
| `overflowing_add` | Returns `(wrapped, true)` | Multi-word / big-integer carry arithmetic |

---

## Study Resources for Track 01

- **Read:** [The Rust Book — Ch. 3: Common Programming Concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- **Read:** [The Rust Book — Ch. 7: Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- **Read:** [Rust by Example — Primitives & Flow of Control](https://doc.rust-lang.org/rust-by-example/primitives.html)
- **Watch:** [Let's Get Rusty (`@letsgetrusty`)](https://www.youtube.com/@letsgetrusty) — Rust Book Ch. 3 & Ch. 7 playlists
- **Watch:** [No Boilerplate (`@NoBoilerplate`)](https://www.youtube.com/@NoBoilerplate) — *Fast Rust Mental Models*

---

## Run Tests

```bash
cargo test -p foundations
cargo test -p foundations --test exercises -- --nocapture
```
