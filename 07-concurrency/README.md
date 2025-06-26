# Track 07 — Fearless Concurrency & Atomics

Learn how Rust eliminates data races at compile time via `Send`/`Sync`, safe scoped threads, message passing, deadlock-free lock ordering, lock-free atomics, and a production-style `ThreadPool`.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/threads.rs`](src/threads.rs) | `thread::spawn` + `move`, `thread::scope` zero-`Arc` stack borrowing |
| [`src/channels.rs`](src/channels.rs) | `mpsc::channel` fan-in, graceful sender-drop EOF, `sync_channel` backpressure |
| [`src/shared_state.rs`](src/shared_state.rs) | `Arc<Mutex<T>>`, strict lock-ID ordering preventing AB-BA deadlocks, `Arc<RwLock<T>>` |
| [`src/atomics.rs`](src/atomics.rs) | Lock-free `IdGenerator` (`Relaxed`) and educational RAII `SpinLock<T>` (`Acquire`/`Release`) |
| [`src/thread_pool.rs`](src/thread_pool.rs) | Work-queue `ThreadPool` with `catch_unwind` panic isolation and graceful `Drop` |

## Mental Models & Study Resources

- [Concurrency, `Send`/`Sync` & Memory Ordering Guide](../docs/mental-models/concurrency-atomics.md)
- **Read:** [The Rust Book — Ch. 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- **Read:** [Rust Atomics and Locks (Mara Bos)](https://marabos.nl/atomics/)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Atomics and Memory Ordering* & *Channels*

## Run Tests

```bash
cargo test -p concurrency
```
