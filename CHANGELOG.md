# Changelog

All notable milestones in **Rust-Learning** are documented here.

## Unreleased

### Added
- Root Cargo workspace tying together `first_project`, 9 progressive learning crates (`01-foundations` through `09-systems-unsafe-macros`), and 5 systems capstones (`10-capstones/*`).
- Curated Resource Atlas (`docs/resources.md`), 6 visual Mermaid Mental-Model guides (`docs/mental-models/`), and 3 quick-reference cheatsheets (`docs/cheatsheets/`).
- Fixed original `first_project` compile errors & memory comments and wired `advance.rs` as a runnable binary with a minimal stdlib executor.
- Complete stdlib-only implementations of: custom iterators, Type-State machines, iterative-Drop linked stack, Arena graph allocator, `SpinLock`, `ThreadPool`, event-driven `MiniExecutor`, declarative macros, safe `unsafe` wrappers, zero-copy binary parser, `minigrep-cli`, `kv-lsm-store`, `multithreaded-http`, `mini-redis`, and `bytecode-vm`.
- GitHub Actions CI workflow verifying `cargo fmt`, `cargo clippy`, and `cargo test --workspace`.
