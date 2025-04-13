# Borrow-Checker Compiler Error Field Guide

When `rustc` rejects your code, it is pointing to a real aliasing or lifetime hazard. Use this field guide to diagnose the 6 most common errors instantly.

---

### `E0382` — Use of moved value
- **Why:** A non-`Copy` value (`String`, `Vec<T>`) was moved into another variable or function call, then read again.
- **Fixes (in order of idiomatic preference):**
  1. Borrow instead of taking ownership (`fn inspect(s: &str)` instead of `fn inspect(s: String)`).
  2. Return ownership back or mutate in place (`&mut String`).
  3. Explicitly `.clone()` when two independent owners are genuinely required.

### `E0502` — Cannot borrow `x` as mutable because it is also borrowed as immutable
- **Why:** Violates Aliasing XOR Mutability — an immutable borrow is still live when you ask for `&mut x`.
- **Fixes:**
  1. Finish reading the immutable borrow before mutating (rely on NLL).
  2. Copy small `Copy` data out (`let len = vec.len();`) before mutating `vec`.
  3. Split struct fields into local borrows (`let a = &mut s.a; let b = &s.b;`) or use `slice.split_at_mut()`.

### `E0507` — Cannot move out of `&self` / `&mut self` / borrowed content
- **Why:** Moving a field out of a reference would leave the caller holding uninitialized memory.
- **Fixes:**
  1. Return a reference (`&self.field`) or `.clone()`.
  2. For `&mut self`, use `std::mem::take(&mut self.field)` or `std::mem::replace(&mut self.field, new_val)`.
  3. Wrap optional fields in `Option<T>` and call `self.field.take()`.

### `E0597` — `x` does not live long enough
- **Why:** A reference outlives the stack variable it points to (dangling pointer prevented!).
- **Fixes:**
  1. Return an owned value (`String` instead of `&str`) when creating data inside a function.
  2. Move the owned binding to an outer scope so it outlives the borrow.
  3. For threads (`thread::spawn`), capture by value with `move ||` or use `std::thread::scope`.

### `E0106` — Missing lifetime specifier
- **Why:** After applying the 3 elision rules, `rustc` cannot tell which input reference an output reference borrows from.
- **Fixes:**
  1. Annotate explicit lifetimes (`fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`).
  2. Use separate `'a`, `'b` lifetimes when the output only borrows from one input.

### `E0505` — Cannot move out of `x` because it is borrowed
- **Why:** You tried to drop or move an owner while a live reference still points into it.
- **Fix:** Ensure all borrows end before moving or calling `drop(x)`.
