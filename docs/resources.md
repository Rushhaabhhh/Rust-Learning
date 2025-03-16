# Rust Master Resource Atlas

A curated, single-stop study reference of the best **official documentation**, **free books**, **YouTube channels**, **interactive exercises**, and **production ecosystem crates** for mastering Rust from day one to systems engineering.

---

## 1. Official Books & Authoritative Docs

| Resource | Level | Best For | Link |
| --- | --- | --- | --- |
| **The Rust Programming Language ("The Book")** | Beginner → Intermediate | Complete foundational walkthrough written by the Rust team | https://doc.rust-lang.org/book/ |
| **Rust by Example** | Beginner → Intermediate | Learning syntax through compact, runnable examples | https://doc.rust-lang.org/rust-by-example/ |
| **Comprehensive Rust (Google)** | Beginner → Systems | Structured 4-day systems course (basics, generics, concurrency, bare-metal) | https://google.github.io/comprehensive-rust/ |
| **The Cargo Book** | All Levels | Workspaces, profiles, feature flags, dependency resolution, tests | https://doc.rust-lang.org/cargo/ |
| **Rust Standard Library (`std`) Docs** | All Levels | Authoritative API reference, trait impls, complexity guarantees | https://doc.rust-lang.org/std/ |
| **The Rust Reference** | Intermediate → Advanced | Formal language spec, memory layout, drop order, expressions | https://doc.rust-lang.org/reference/ |
| **Effective Rust (David Drysdale)** | Intermediate → Senior | 35 concrete guidelines for idiomatic production Rust | https://www.lurklurk.org/effective-rust/ |
| **Rust Design Patterns** | Intermediate → Senior | Idioms, RAII guards, newtypes, type-state, anti-patterns | https://rust-unofficial.github.io/patterns/ |
| **Rust API Guidelines** | Intermediate → Senior | Naming, trait derives, error design, semver checklist | https://rust-lang.github.io/api-guidelines/ |
| **Learning Rust With Entirely Too Many Linked Lists** | Intermediate → Advanced | Deep mastery of ownership, `Box`, `Rc`, `RefCell`, and `unsafe` | https://rust-unofficial.github.io/too-many-lists/ |
| **Rust Atomics and Locks (Mara Bos)** | Advanced | Memory ordering (`Acquire`/`Release`/`SeqCst`), atomics, building locks | https://marabos.nl/atomics/ |
| **Asynchronous Programming in Rust** | Advanced | `Future`, `Pin`, `Waker`, executors, streams, cancellation | https://rust-lang.github.io/async-book/ |
| **The Rustonomicon** | Advanced | Unsafe Rust, raw pointers, aliasing, variance, FFI, drop check | https://doc.rust-lang.org/nomicon/ |
| **The Rust Performance Book** | Advanced | Profiling, reducing allocations, hashing, SIMD, compile-time tuning | https://nnethercote.github.io/perf-book/ |

---

## 2. Best YouTube Channels for Learning Rust

| Channel | Level | What to Watch | Link |
| --- | --- | --- | --- |
| **Let's Get Rusty** | Beginner → Intermediate | Full chapter-by-chapter *Rust Book* series, Traits, Error Handling, Async | https://www.youtube.com/@letsgetrusty |
| **No Boilerplate** | All Levels | Crisp, fast mental models on ownership, type-driven design, and systems reliability | https://www.youtube.com/@NoBoilerplate |
| **Jon Gjengset (`@jonhoo`)** | Intermediate → Expert | *Crust of Rust* series: Lifetimes, Iterators, Smart Pointers, Atomics & Memory Ordering, Channels, Send/Sync, Async/Await, Macros, Variance | https://www.youtube.com/@jonhoo |
| **Ryan Levick** | Beginner → Advanced | Deep conceptual walkthroughs of ownership, traits, and Rust memory internals | https://www.youtube.com/@RyanLevick |
| **Jeremy Chone** | Intermediate → Production | Real-world Rust backend architecture, error design, Axum, SQLx, workspace structure | https://www.youtube.com/@JeremyChone |
| **Code to the Moon** | Intermediate → Advanced | Async Rust internals, Tokio scheduling, systems & networking concepts | https://www.youtube.com/@codetothemoon |
| **Chris Biscardi** | Intermediate | Practical Rust CLI tools, game dev (Bevy), and ecosystem crate guides | https://www.youtube.com/@chrisbiscardi |
| **Low Level** | Systems | Memory safety, pointers, stack frames, C vs Rust systems fundamentals | https://www.youtube.com/@LowLevelTV |

---

## 3. Recommended Study Order by Track

| Track in This Repo | Read Alongside | Watch Alongside |
| --- | --- | --- |
| **01 Foundations** | Rust Book Ch. 1–3, 7 | Let's Get Rusty (Rust Book Ch. 1–3) |
| **02 Ownership & Lifetimes** | Rust Book Ch. 4, 10.3 | Ryan Levick (Ownership) + Jon Gjengset (*Crust of Rust: Lifetime Annotations*) |
| **03 Types & Errors** | Rust Book Ch. 5–6, 9; Effective Rust Item 4 | No Boilerplate (Error Handling) + Jeremy Chone (Rust Error Handling) |
| **04 Collections & Iterators** | Rust Book Ch. 8, 13 | Jon Gjengset (*Crust of Rust: Iterators*) |
| **05 Generics & Traits** | Rust Book Ch. 10, 17, 19; Rust Design Patterns | Jon Gjengset (*Crust of Rust: Dispatch and Fat Pointers*) |
| **06 Smart Pointers** | Rust Book Ch. 15; *Too Many Linked Lists* | Jon Gjengset (*Crust of Rust: Smart Pointers and Interior Mutability*) |
| **07 Concurrency & Atomics** | Rust Book Ch. 16; *Rust Atomics and Locks* Ch. 1–4 | Jon Gjengset (*Crust of Rust: Atomics and Memory Ordering*, *Channels*, *Send/Sync*) |
| **08 Async Internals** | Async Book; Tokio Tutorial | Jon Gjengset (*Crust of Rust: async/await*) + Code to the Moon |
| **09 Macros & Unsafe** | Rust Book Ch. 19; The Rustonomicon | Jon Gjengset (*Crust of Rust: Declarative Macros*, *Subtyping and Variance*) |
| **10 Capstones** | Rust Book Ch. 12 & 20; Rust Performance Book | Jon Gjengset live-coding streams |

---

## 4. Interactive Practice Platforms

- **Rustlings** (official micro-exercises fixing compiler errors): https://github.com/rust-lang/rustlings
- **Rust Playground** (browser compiler + MIR / LLVM IR / Assembly inspector): https://play.rust-lang.org/
- **Exercism — Rust Track** (mentored exercises): https://exercism.org/tracks/rust
- **Compiler Explorer (Godbolt)** (inspect zero-cost abstractions in assembly): https://godbolt.org/

---

## 5. Production Rust Crate Ecosystem Map

All crates inside this repository use the **Rust standard library only** so you master how internals work from scratch and can run `cargo test --workspace` completely offline. Once you build production services, here are the industry-standard crates for each problem space:

| Category | Standard Crate(s) | Official Docs |
| --- | --- | --- |
| **Async Runtime** | `tokio` | https://tokio.rs/tokio/tutorial |
| **Serialization** | `serde`, `serde_json`, `bincode` | https://serde.rs/ |
| **HTTP Server / Web** | `axum`, `actix-web`, `tower` | https://docs.rs/axum |
| **HTTP Client** | `reqwest` | https://docs.rs/reqwest |
| **CLI Argument Parsing** | `clap` | https://docs.rs/clap |
| **Error Handling** | `thiserror` (libraries), `anyhow` (apps) | https://docs.rs/thiserror & https://docs.rs/anyhow |
| **Data Parallelism** | `rayon` | https://docs.rs/rayon |
| **Lock-Free & Channels** | `crossbeam`, `parking_lot`, `dashmap` | https://docs.rs/crossbeam |
| **Structured Logging / Tracing** | `tracing`, `tracing-subscriber` | https://docs.rs/tracing |
| **Databases** | `sqlx`, `diesel`, `rusqlite` | https://docs.rs/sqlx |
| **Property & Fuzz Testing** | `proptest`, `criterion` (benchmarks) | https://docs.rs/criterion |
