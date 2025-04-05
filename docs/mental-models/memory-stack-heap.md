# Mental Model: Stack, Heap, Move, Copy & Drop

Understanding *where* bytes live in memory makes Rust's borrow checker feel obvious instead of mysterious.

---

## 1. Stack vs Heap Memory Layout

```mermaid
flowchart LR
    subgraph STACK["Illustrative stack frame"]
        X["x: i32 = 42\n(4 bytes inline)"]
        S["s: String (24 bytes on 64-bit)\nptr: 0x7f00...\nlen: 5\ncap: 5"]
        SL["slice: &str (16 bytes fat pointer)\nptr: 0x7f00...+1\nlen: 3"]
    end

    subgraph HEAP["Heap allocation managed by the String"]
        BUF["[ 'h' | 'e' | 'l' | 'l' | 'o' ]\n0x7f00..."]
    end

    S --> BUF
    SL --> BUF
```

| Property | Stack | Heap |
| --- | --- | --- |
| **Allocation** | Local storage managed with the current call frame | Storage requested from an allocator |
| **Size** | A sized handle can refer to storage managed separately | An allocation can hold fixed-size or dynamically sized data |
| **Layout** | Locals may also be kept in registers or optimized away | A single `Vec` or `String` buffer is contiguous |
| **Cleanup** | Popped automatically on function return | Released when the owning value is dropped in this example |

---

## 2. Why Move Exists (Preventing Double-Free)

When you write `let s2 = s1;` for a `String`:

```mermaid
flowchart TD
    A["s1 owns heap buffer 0x7f00"] --> B["let s2 = s1; (ownership of the handle transfers)"]
    B --> C["Compiler marks s1 INVALIDATED (moved)"]
    C --> D["Only s2 runs Drop at end of scope\n=> Zero double-free!"]
```

- **Common copyable types** (`i32`, `f64`, `bool`, `char`, `&T`, tuples/arrays of `Copy` types) implement `Copy`: the language permits implicit duplication of the value, so `let y = x;` keeps `x` valid.
- **Resource-owning types** (`String`, `Vec<T>`, `Box<T>`, `File`, `TcpStream`) implement `Drop` and **cannot** implement `Copy`. Assigning them transfers ownership (**move**). If you genuinely want a second heap buffer, call `.clone()` explicitly when an independent owned copy is needed.

---

## 3. Deterministic LIFO `Drop` Order

1. Local variables in a block are dropped in **reverse order of declaration** (LIFO).
2. Struct fields are dropped in **declaration order** (top to bottom), *after* the struct's own `Drop::drop(&mut self)` body runs.
3. This gives Rust **RAII** (Resource Acquisition Is Initialization): locks (`MutexGuard`), files, sockets, and heap buffers release deterministically without a garbage collector.

## Further Reading & Videos
- [The Rust Book — Ch. 4.1: What is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [The Rust Reference — Destructors](https://doc.rust-lang.org/reference/destructors.html)
- [Ryan Levick (`@RyanLevick`)](https://www.youtube.com/@RyanLevick) — Ownership & Memory Layout deep dives
