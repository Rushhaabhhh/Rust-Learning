# Mental Model: Async/Await, State Machines, `Pin` & `Waker`

Unlike JavaScript Promises (eagerly pushed on creation), **Rust `Future`s are lazy, zero-allocation state machines driven by polling**.

```mermaid
sequenceDiagram
    participant EX as Executor (Task Queue)
    participant FUT as Future State Machine
    participant REA as Reactor / Timer Thread

    EX->>FUT: poll(Pin<&mut self>, &mut Context)
    FUT->>REA: Register Waker (clone)
    FUT-->>EX: Poll::Pending (park task, do NOT busy-spin!)
    Note over REA: I/O or timer completes
    REA->>EX: waker.wake() -> re-enqueue task
    EX->>FUT: poll(Pin<&mut self>, &mut Context)
    FUT-->>EX: Poll::Ready(output)
```

## Why `Pin<P>` Exists
When `rustc` compiles an `async fn`, local variables held across an `.await` point become fields of an anonymous enum state machine. If one local variable borrows another (`let x = ...; let r = &x; foo().await;`), the state machine becomes **self-referential**. Moving it in memory would invalidate `r`!
- **`Pin<&mut T>`** guarantees the pointee will **never be moved** again in memory (unless `T: Unpin`).
- Most normal types (`i32`, `String`, `Vec<T>`) implement `Unpin` automatically; compiler-generated `async` futures are `!Unpin` and must be pinned (stack `std::pin::pin!` or heap `Box::pin`).

## Further Reading & Videos
- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/)
- [Tokio Official Tutorial](https://tokio.rs/tokio/tutorial)
- [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: async/await*
- [Code to the Moon (`@codetothemoon`)](https://www.youtube.com/@codetothemoon) — *Async Rust Internals*
