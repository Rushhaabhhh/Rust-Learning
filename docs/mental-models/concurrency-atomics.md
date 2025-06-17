# Mental Model: Fearless Concurrency, `Send`/`Sync` & Memory Ordering

## 1. `Send` and `Sync` Marker Traits

| Trait | Meaning | Examples | NOT Implemented For |
| --- | --- | --- | --- |
| **`Send`** | Safe to **transfer ownership** to another thread | `String`, `Vec<T>`, `Arc<T>`, `Mutex<T>` | `Rc<T>` (non-atomic refcount), `MutexGuard<'a, T>`, raw pointers `*const T` |
| **`Sync`** | Safe to **share `&T`** across threads simultaneously (`T: Sync` iff `&T: Send`) | `i32`, `Arc<T>`, `Mutex<T>`, `AtomicUsize` | `Rc<T>`, `Cell<T>`, `RefCell<T>` (non-atomic interior mutability) |

```mermaid
flowchart LR
    T["Need thread-safe shared mutation?"]
    T -- "Message passing\n(prefer first!)" --> MPSC["std::sync::mpsc::channel\n(Ownership moves across threads)"]
    T -- "Shared read-heavy state" --> RW["Arc<RwLock<T>>\n(Many readers OR 1 writer)"]
    T -- "Shared read/write state" --> MTX["Arc<Mutex<T>>\n(Exclusive lock + poisoning)"]
    T -- "Single counter / flag" --> ATM["Arc<AtomicUsize / AtomicBool>\n(Lock-free CPU instructions)"]
```

---

## 2. Atomic Memory Ordering Cheat Sheet (Mara Bos's Model)

CPU cores and compilers reorder memory instructions unless synchronized by atomic orderings:

| Ordering | Guarantee | Typical Use |
| --- | --- | --- |
| `Relaxed` | Atomicity only — NO happens-before ordering with other memory | Pure telemetry counters, stats |
| `Release` (on stores) | Synchronizes with an acquire operation that reads this release or its release sequence | Publishing ready data / unlocking a spinlock |
| `Acquire` (on loads) | Reading a matching release establishes a happens-before relationship with the work before that release | Reading published data / locking a spinlock |
| `AcqRel` (on RMW) | Both `Acquire` and `Release` | `fetch_add` / `compare_exchange` |
| `SeqCst` | Participates in a single total order of sequentially consistent operations | When unsure; multi-variable Dekker/Peterson flags |

## Further Reading & Videos
- [The Rust Book — Ch. 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Rust Atomics and Locks (Mara Bos)](https://marabos.nl/atomics/)
- [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Atomics and Memory Ordering*, *Channels*, *Send/Sync*
