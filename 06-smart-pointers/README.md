# Track 06 — Smart Pointers & Interior Mutability

Understand heap indirection (`Box`), shared ownership (`Rc`/`Weak`), runtime borrow checking (`Cell`/`RefCell`), iterative `Drop`, and the idiomatic Rust Arena pattern for graphs.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/box_deref.rs`](src/box_deref.rs) | Recursive `Box<Expr>` AST, custom `MyBox<T>` with `Deref`/`DerefMut` coercion |
| [`src/rc_weak.rs`](src/rc_weak.rs) | `Rc<T>` strong counts vs `Weak<T>` parent links preventing reference cycles |
| [`src/interior_mutability.rs`](src/interior_mutability.rs) | `Cell<T>` (Copy, zero borrow flag) vs `RefCell<T>` (`try_borrow_mut`) |
| [`src/linked_stack.rs`](src/linked_stack.rs) | Safe singly-linked stack with `Iter`, `IntoIter`, and non-recursive `Drop` (50k nodes!) |
| [`src/arena.rs`](src/arena.rs) | Cache-friendly index-based `GraphArena<T>` handling cyclic graphs without `Rc<RefCell>` |

## Study Resources

- **Read:** [The Rust Book — Ch. 15: Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- **Read:** [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Smart Pointers and Interior Mutability*

## Run Tests

```bash
cargo test -p smart-pointers
```
