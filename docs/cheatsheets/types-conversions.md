# Type Conversion & Borrowing Traits Cheat Sheet

| Trait | Ownership | Fallible? | Primary Use Case |
| --- | --- | :---: | --- |
| `From<T>` / `Into<U>` | Consuming (moves value) | No | Value-to-value infallible conversion (always implement `From`, get `Into` free) |
| `TryFrom<T>` / `TryInto<U>` | Consuming | Yes (`Result`) | Validated domain types (`Email::try_from`), narrowing numeric casts |
| `AsRef<T>` / `AsMut<T>` | Borrowing (`&self -> &T`) | No | Ergonomic function parameters (`impl AsRef<Path>`, `impl AsRef<[u8]>`) |
| `Borrow<T>` | Borrowing (`&self -> &T`) | No | Lookup keys in `HashMap`/`BTreeMap` — requires identical `Hash`, `Eq`, `Ord` semantics |
| `Deref<Target = T>` | Borrowing (`&self -> &T`) | No | Transparent access to an inner value, including `String` → `str` and `Vec<T>` → `[T]` |
| `Cow<'a, B>` | Borrowed **or** Owned | No | Avoid heap allocation in the common read-only path; allocate only when mutating |
| `FromStr` (`str::parse`) | Borrowing `&str` → Owned | Yes (`Result`) | Text-to-value parsing (`"8080".parse::<u16>()`) |

## Idiomatic Rules
- Prefer implementing `From<T>` when coherence allows it. The blanket implementation supplies `Into`.
- **Do not abuse `Deref` to fake OOP inheritance** — reserve it for smart pointers and transparent wrapper handles.
- **Accept `&str` / `&[T]`** (not `&String` / `&Vec<T>`) for simple borrows, and **`impl AsRef<Path>`** for path APIs.
