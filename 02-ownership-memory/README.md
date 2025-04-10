# Track 02 — Ownership, Borrowing, Slices & Lifetimes

The heart of Rust. Master this track and the rest of the language clicks into place.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/ownership.rs`](src/ownership.rs) | `Copy` vs Move, deterministic LIFO `Drop`, partial moves, `std::mem::take` & `replace` |
| [`src/borrowing.rs`](src/borrowing.rs) | Aliasing XOR Mutability, Non-Lexical Lifetimes (NLL), disjoint field borrows, `split_at_mut`, reborrowing |
| [`src/slices_strings.rs`](src/slices_strings.rs) | `&str` vs `String`, UTF-8 byte boundaries (`is_char_boundary`), fat pointer sizes |
| [`src/lifetimes.rs`](src/lifetimes.rs) | `'a` annotations, independent `'a`/`'b` lifetimes, zero-copy `Excerpt<'a>` & `StrSplit<'a, 'b>` (inspired by Jon Gjengset's *Crust of Rust*) |

## Mental Models & Cheatsheets

- [Stack, Heap, Move, Copy & Drop](../docs/mental-models/memory-stack-heap.md)
- [Ownership, Borrowing & NLL](../docs/mental-models/ownership-borrowing.md)
- [Lifetimes, Subtyping & Variance](../docs/mental-models/lifetimes-variance.md)
- [Borrow-Checker Error Field Guide](../docs/cheatsheets/compiler-errors.md)

## Study Resources

- **Read:** [The Rust Book — Ch. 4: Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) & [Ch. 10.3: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Lifetime Annotations* & *Subtyping and Variance*
- **Watch:** [Ryan Levick (`@RyanLevick`)](https://www.youtube.com/@RyanLevick) — Ownership & Borrowing deep dives

## Run Tests

```bash
cargo test -p ownership-memory
```
