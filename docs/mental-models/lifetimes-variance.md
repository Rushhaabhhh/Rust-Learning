# Mental Model: Lifetimes, Elision & Variance

## 1. The 3 Lifetime Elision Rules

The compiler fills in omitted lifetimes using three deterministic rules before asking you for annotations:

1. **Each elided input reference** gets its own distinct lifetime parameter: `fn f(x: &str, y: &str)` → `fn f<'a, 'b>(x: &'a str, y: &'b str)`.
2. **If there is exactly one input lifetime**, that lifetime is assigned to all elided output lifetimes: `fn f(x: &str) -> &str` → `fn f<'a>(x: &'a str) -> &'a str`.
3. **If one of the inputs is `&self` or `&mut self`**, the lifetime of `self` is assigned to all elided output lifetimes.

If an output reference still has no assigned lifetime after Rules 1–3, `rustc` asks you to annotate explicitly (E0106).

---

## 2. The `'static` Misconception

| Meaning | Example | Truth |
| --- | --- | --- |
| `&'static str` | `"hello"` | Borrowed reference that lives for the entire program (read-only binary data or leaked heap) |
| `T: 'static` (trait bound) | `thread::spawn(move \|\| ...)` | Means "`T` contains **no non-`'static` borrowed references**". An owned `String` satisfies `T: 'static` even though it is dropped in 1 millisecond! |

---

## 3. Subtyping & Variance (Why `&mut T` Is Strict)

`'static` is a subtype of any shorter lifetime `'a` (`'static: 'a`) — anywhere a short-lived `&'a str` is expected, a long-lived `&'static str` is safe to pass.

| Type Constructor | Variance over `'a` | Variance over `T` | Intuition |
| --- | --- | --- | --- |
| `&'a T` | **Covariant** | **Covariant** | Can shorten `'a` safely (read-only) |
| `&'a mut T` | **Covariant** | **Invariant** | Can shorten `'a`, but **cannot** change `T`'s lifetime (or caller could write a short-lived ref into a `'static` slot!) |
| `Box<T>`, `Vec<T>`, `Arc<T>` | — | **Covariant** | Owns `T` directly |
| `Cell<T>`, `RefCell<T>`, `UnsafeCell<T>` | — | **Invariant** | Interior mutability prevents shrinking `T` |
| `fn(T) -> U` | — | **Contravariant** in `T`, **Covariant** in `U` | Function accepting any `&'a str` can be used where a `fn(&'static str)` is needed |

## Further Reading & Videos
- [The Rustonomicon — Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)
- [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Subtyping and Variance*
