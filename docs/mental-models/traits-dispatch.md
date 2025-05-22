# Mental Model: Static vs Dynamic Trait Dispatch (Fat Pointers & Vtables)

```mermaid
flowchart LR
    subgraph FAT["&dyn Notifier (conceptual layout)"]
        DP["data_ptr"]
        VP["vtable_ptr"]
    end

    subgraph DATA["Concrete Value (Heap or Stack)"]
        SL["SlackNotifier { channel: 'alerts' }"]
    end

    subgraph VTABLE["Vtable metadata (illustrative)"]
        DROP["drop_in_place()"]
        META["size & alignment"]
        M1["channel_name -> fn ptr"]
        M2["format_alert -> fn ptr"]
    end

    DP --> SL
    VP --> VTABLE
```

| Dimension | Static Dispatch (`fn f<T: Trait>(x: &T)` / `impl Trait`) | Dynamic Dispatch (`&dyn Trait` / `Box<dyn Trait>`) |
| --- | --- | --- |
| **Mechanism** | **Monomorphization** (specialized copy per concrete type) | **Vtable indirection** via 2-word fat pointer `(data, vtable)` |
| **Runtime behavior** | Direct dispatch can allow inlining | Indirect dispatch can reduce inlining opportunities |
| **Binary Size / Compile Time** | Specialization can increase code size | Sharing code across types can reduce code size |
| **Heterogeneous `Vec`** | Not possible directly (use an `enum` for closed sets) | Easy (`Vec<Box<dyn Trait>>` for open plugin sets) |

## Dyn-Compatibility (Object Safety) Checklist
For a method to be callable through `dyn Trait`, check that it meets these common requirements:
1. Take a receiver (`&self`, `&mut self`, `self: Box<Self>`, `self: Arc<Self>`, etc.).
2. Do **not** have generic type parameters (`fn foo<U>(&self, u: U)` cannot have infinite vtable entries).
3. Do **not** return bare `Self` (the caller doesn't know `Self`'s concrete stack size!).

The diagram illustrates the call mechanism. Consult the [Rust Reference](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility) for the full dyn compatibility rules.

## Further Reading & Videos
- [The Rust Book — Ch. 17.2: Using Trait Objects](https://doc.rust-lang.org/book/ch17-02-trait-objects.html)
- [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Dispatch and Fat Pointers*
