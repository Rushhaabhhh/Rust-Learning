# Rust-Learning — Zero to Systems Mastery

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Dependencies](https://img.shields.io/badge/dependencies-stdlib%20only%20(100%25%20offline)-brightgreen)
![License](https://img.shields.io/badge/license-MIT-blue)

A Rust study workspace with runnable lessons and a roadmap from core syntax to systems programming. The curriculum table shows which tracks are ready.

---

## Learning Path Architecture

```mermaid
flowchart LR
    T0["00: Setup\nfirst_project"] --> T1["01: Foundations\nTypes & Control Flow"]
    T1 --> T2["02: Ownership\nBorrowing & Lifetimes"]
    T2 --> T3["03: Types & Errors\nEnums, Option, Result"]
    T3 --> T4["04: Collections\nIterators & Closures"]
    T4 --> T5["05: Traits & Generics\nDispatch & Type-State"]
    T5 --> T6["06: Smart Pointers\nBox, Rc, RefCell, Arena"]
    T6 --> T7["07: Concurrency\nThreads, Locks, Atomics"]
    T7 --> T8["08: Async Internals\nFuture, Pin, Executor"]
    T8 --> T9["09: Systems Rust\nMacros, Unsafe, Zero-Copy"]
    T9 --> T10["10: Capstones\nCLI, KV-DB, HTTP, Redis, VM"]
```

---

## Core Rust Mental Model (Read This First)

Safe Rust uses ownership and borrowing to prevent errors such as dangling
references and data races. A local binding can own a fixed-size handle such
as a `String` while the handle manages a separate, growable buffer.

```mermaid
flowchart LR
    OWNER["Local binding owns a String"] --> HANDLE["String handle: pointer, length, capacity"]
    HANDLE --> BUFFER["Heap allocation: UTF-8 bytes"]
    SLICE["Borrowed str slice: pointer and length"] --> BUFFER
    OWNER --> DROP["Scope exit drops the owned String"]
```

Use the [standard library's String representation guide](https://doc.rust-lang.org/std/string/struct.String.html#representation) for the details.

---

## Quick Start

```bash
# 1. Verify Rust & Cargo are installed (https://rustup.rs/)
rustc --version && cargo --version

# 2. Run all tests across the entire workspace (100% offline, zero external crates)
cargo test --workspace

# 3. Run a specific track's tests with println! output visible
cargo test -p foundations -- --nocapture

# 4. Run the original starter binaries
cargo run -p first_project
cargo run -p first_project --bin advance
```

---

## Curriculum Map (10 Tracks + 5 Capstones)

| Track | Crate / Directory | Core Concepts | Status |
| --- | --- | --- | --- |
| **00** | [`first_project/`](first_project/) | Starter walkthrough (`main.rs`) + intermediate sampler (`bin/advance.rs`) | Ready |
| **01** | [`01-foundations/`](01-foundations/) | Immutability, shadowing, overflow arithmetic, control flow, modules & visibility | Ready |
| **02** | [`02-ownership-memory/`](02-ownership-memory/) | Stack/heap, Move vs Copy, NLL borrow checker, UTF-8 slices, lifetimes & elision | Ready |
| **03** | [`03-types-patterns/`](03-types-patterns/) | Struct builders, algebraic enums, exhaustive `match`, `Option`/`Result`, custom `Error` | Ready |
| **04** | [`04-collections-iterators/`](04-collections-iterators/) | `Vec` growth, `HashMap` Entry API, `BTreeMap`, `Fn`/`FnMut`/`FnOnce`, custom iterators | Ready |
| **05** | [`05-generics-traits/`](05-generics-traits/) | Trait bounds, associated types, static vs dynamic dispatch, `Cow`, Type-State pattern | Ready |
| **06** | [`06-smart-pointers/`](06-smart-pointers/) | `Box`, `Rc`/`Weak` cycle safety, `Cell`/`RefCell`, safe linked stack, Arena allocator | Ready |
| **07** | [`07-concurrency/`](07-concurrency/) | OS & scoped threads, `mpsc` channels, `Arc`/`Mutex`/`RwLock`, atomics, `ThreadPool` | Ready |
| **08** | [`08-async-internals/`](08-async-internals/) | `Future`, `Poll`, `Pin`/`Unpin`, `Waker`, timer future, single-threaded async executor | Ready |
| **09** | [`09-systems-unsafe-macros/`](09-systems-unsafe-macros/) | Declarative `macro_rules!`, safe wrappers over `unsafe` & FFI, zero-copy binary parser | Ready |
| **10** | [`10-capstones/`](10-capstones/) | `minigrep-cli`, `kv-lsm-store`, `multithreaded-http`, `mini-redis`, `bytecode-vm` | Ready |

---

## Study Guides, Mental Models & Resource Atlas

- **[Master Resource Atlas (`docs/resources.md`)](docs/resources.md)** — Curated official books, top YouTube channels (`@jonhoo`, `@letsgetrusty`, `@NoBoilerplate`, `@JeremyChone`, `@RyanLevick`), practice sites, and the production Rust crate ecosystem map (Tokio, Serde, Axum, Clap, Rayon, SQLx, Tracing).
- **Mental Models (`docs/mental-models/`):** Stack & Heap, Ownership & Borrowing, Lifetimes & Variance, Trait Dispatch & Vtables, Concurrency & Atomics, Async Runtime Internals *(added progressively with each track)*.
- **Cheatsheets (`docs/cheatsheets/`):** Borrow-Checker Error Field Guide, Error Handling Decision Matrix, Type Conversion Traits (`From`/`Into`/`AsRef`/`Deref`/`Cow`).

---

## How to Study With This Repository

1. **Read the track README & mental-model doc first** to build the visual model before reading syntax.
2. **Watch the linked YouTube deep dive** for tough topics (Ownership, Lifetimes, Atomics, Async).
3. **Read the `src/*.rs` modules top to bottom** — every module explains *why* Rust enforces each rule, not just how to make the compiler happy.
4. **Break the code intentionally** (comment out a clone, hold two `&mut` borrows, trigger overflow) to learn how `rustc` diagnostics guide you.
5. **Run `cargo test -p <crate>`** and add your own test cases before moving to the next track.
