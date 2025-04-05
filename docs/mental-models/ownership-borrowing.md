# Mental Model: Ownership, Borrowing & NLL

## The Golden Rule: Aliasing XOR Mutability

At any point in a program's execution, a value can have **either**:
- **Any number of shared immutable references** (`&T` — read-only aliases), **OR**
- **Exactly one exclusive mutable reference** (`&mut T` — unique writer)

```mermaid
stateDiagram-v2
    [*] --> Owned: let mut data = Vec::new()
    Owned --> SharedRead: &data (1..N readers allowed)
    SharedRead --> SharedRead: another &data
    SharedRead --> Owned: last reader use ends (NLL)
    Owned --> ExclusiveWrite: &mut data (1 writer only)
    ExclusiveWrite --> Owned: last writer use ends (NLL)
    Owned --> [*]: Drop runs on scope exit
```

### Why This Single Rule Eliminates Whole Classes of Bugs
1. **No Iterator Invalidation:** You cannot call `vec.push(x)` (needs `&mut vec`) while iterating `for item in &vec` (holds `&vec`), so reallocation can never leave a dangling pointer.
2. **No Data Races:** A data race requires two threads accessing the same memory concurrently where at least one writes without synchronization. Aliasing XOR Mutability makes unsynchronized shared mutation unrepresentable in safe Rust.
3. **Compiler Optimizations:** Exclusive borrows can let the compiler rule out some aliasing and optimize memory accesses.

---

## Non-Lexical Lifetimes (NLL)

With non-lexical lifetimes, the compiler can often end a borrow after its last use, before the enclosing block ends:

```rust
let mut text = String::from("rust");
let r1 = &text;
let r2 = &text;
println!("{r1} {r2}"); // <-- last use of r1 and r2! Borrows end HERE.

let r3 = &mut text;    // OK under NLL! No overlap with r1/r2.
r3.push_str("acean");
```

## Disjoint Field & Slice Borrows
The borrow checker understands **struct field granularity**: borrowing `&mut user.name` and `&user.email` simultaneously is valid because they refer to disjoint memory regions. For slices, `slice.split_at_mut(mid)` safely splits one `&mut [T]` into two non-overlapping `&mut [T]` halves.

## Further Reading & Videos
- [The Rust Book — Ch. 4.2: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [No Boilerplate (`@NoBoilerplate`)](https://www.youtube.com/@NoBoilerplate) — *The Borrow Checker Explained*
