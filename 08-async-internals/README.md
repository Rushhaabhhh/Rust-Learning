# Track 08 — Async Rust Internals From Scratch

Before using Tokio, build a working async executor yourself in ~65 lines of safe stdlib Rust so `Future`, `Poll`, `Pin`, and `Waker` are crystal clear.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/future_timer.rs`](src/future_timer.rs) | Hand-written `YieldOnce` and timer-thread `TimerFuture` registering `cx.waker()` |
| [`src/executor.rs`](src/executor.rs) | `MiniExecutor` + `Spawner` using `std::task::Wake` + `mpsc` (zero busy-spinning!) |

## Mental Models & Resources

- [Async State Machines, `Pin` & `Waker` Architecture Guide](../docs/mental-models/async-runtime.md)
- **Read:** [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/) & [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: async/await*

## Run Tests

```bash
cargo test -p async-internals
```
