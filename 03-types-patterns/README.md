# Track 03 — Algebraic Data Types, Pattern Matching & Error Handling

Learn how Rust replaces `null`, inheritance hierarchies, and unchecked exceptions with sum types, exhaustive matching, and composable `Result`/`Option` pipelines.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/structs_builders.rs`](src/structs_builders.rs) | Named structs, newtype tuple structs, ZST markers, `&self`/`&mut self`/`self` receivers, consuming Builder pattern |
| [`src/enums_matching.rs`](src/enums_matching.rs) | Algebraic enums, exhaustive `match`, `if let`, `let ... else`, `while let`, `matches!`, `Option<NonZeroU64>` niche optimization |
| [`src/option_result.rs`](src/option_result.rs) | `map`, `and_then`, `ok_or_else`, `transpose`, collecting `Iterator<Item = Result<T, E>>` |
| [`src/custom_errors.rs`](src/custom_errors.rs) | Hand-written `Display`, `std::error::Error::source()`, and `From<io::Error>` (what `thiserror` generates!) |
| [`tests/integration.rs`](tests/integration.rs) | End-to-end config parsing, builder integration, and `Box<dyn Error>` polymorphic error propagation, and examples contrasting a recoverable error with a panic |

## Study Resources

- **Read:** [The Rust Book — Ch. 5 (Structs)](https://doc.rust-lang.org/book/ch05-00-structs.html), [Ch. 6 (Enums & Pattern Matching)](https://doc.rust-lang.org/book/ch06-00-enums.html), [Ch. 9 (Error Handling)](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- **Read:** [Error Handling Decision Guide](../docs/cheatsheets/error-handling.md)
- **Watch:** [No Boilerplate (`@NoBoilerplate`)](https://www.youtube.com/@NoBoilerplate) — *Make Illegal States Unrepresentable*

## Run Tests

```bash
cargo test -p types-patterns
```
