# Error Handling Decision Guide

Rust separates **expected absence** (`Option`), **recoverable errors** (`Result`), and **unrecoverable bugs/invariant violations** (`panic!`).

```mermaid
flowchart TD
    Q1{"Can this operation\nlegitimately fail?"}
    Q1 -- "No, only absent value\n(e.g., HashMap::get)" --> OPT["Return Option<T>"]
    Q1 -- "Yes, caller should handle it\n(I/O, parsing, network, validation)" --> Q2{"Library crate or\nApplication binary?"}
    Q1 -- "Only if a programming bug\nviolated an internal invariant" --> PANIC["panic! / assert! / unreachable!"]

    Q2 -- "Library crate" --> LIB["Typed Error enum\n(Display + Error + From)\nProd crate: thiserror"]
    Q2 -- "Application / CLI binary" --> APP["Box<dyn Error + Send + Sync>\nProd crate: anyhow / eyre"]
```

## Golden Rules
1. **Never `.unwrap()` on untrusted input** (files, network, user args, env vars). Reserve `.expect("reason")` for invariants that you can prove mathematically cannot fail (e.g., `NonZeroU64::new(1).expect("1 is non-zero")`) and tests.
2. **Use `.ok_or_else(|| ...)` instead of `.ok_or(...)`** whenever constructing the error allocates a `String` — closures are evaluated lazily only on `None`.
3. **Preserve `.source()` chains** so callers and loggers can inspect the root cause (`io::Error`, `ParseIntError`).
4. **Make illegal states unrepresentable** with Algebraic Data Types (enums) before writing runtime validation checks.

## Further Reading & Videos
- [The Rust Book — Ch. 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Effective Rust — Item 4: Prefer idiomatic Error types](https://www.lurklurk.org/effective-rust/errors.html)
- [Jeremy Chone (`@JeremyChone`)](https://www.youtube.com/@JeremyChone) — Production Rust Error Handling
