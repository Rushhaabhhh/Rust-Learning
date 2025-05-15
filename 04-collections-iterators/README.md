# Track 04 — Standard Collections, Closures & Iterators

Master Rust's standard data structures, closure capture semantics, and lazy zero-cost iterator pipelines.

## Modules

| Module | Key Concepts |
| --- | --- |
| [`src/vectors.rs`](src/vectors.rs) | `Vec::with_capacity`, reallocation tracking, `swap_remove` ($O(1)$), `retain`, `windows` |
| [`src/maps_queues.rs`](src/maps_queues.rs) | `HashMap` Entry API, `BTreeMap::range`, `VecDeque` ring buffer, `BinaryHeap` + `Reverse` top-K |
| [`src/closures.rs`](src/closures.rs) | `Fn` / `FnMut` / `FnOnce` hierarchy, `move`, returning `impl Fn`, `LazyOnce` memoizer |
| [`src/iterators.rs`](src/iterators.rs) | Custom `Fibonacci` iterator, `MyFlatten` with `DoubleEndedIterator`, `try_fold` |
| [`tests/exercises.rs`](tests/exercises.rs) | End-to-end log analyzer combining maps, heaps, closures, and iterators |

---

## Standard Collection Complexity Quick Reference

| Collection | Push / Insert | Lookup | Remove | Best For |
| --- | --- | --- | --- | --- |
| `Vec<T>` | $O(1)$ amortized back | $O(1)$ by index | $O(1)$ `swap_remove`, $O(n)$ `remove` | Default sequence; cache-friendly |
| `VecDeque<T>` | $O(1)$ front & back | $O(1)$ by index | $O(1)$ front & back | Queues, ring buffers, BFS |
| `HashMap<K, V>` | $O(1)$ avg | $O(1)$ avg | $O(1)$ avg | Unordered key-value lookup (SipHash DoS-resistant) |
| `BTreeMap<K, V>` | $O(\log n)$ | $O(\log n)$ | $O(\log n)$ | Sorted keys, range queries (`range(a..=b)`) |
| `BinaryHeap<T>` | $O(\log n)$ | $O(1)$ peek max | $O(\log n)$ pop max | Schedulers, top-K, Dijkstra |

## Study Resources

- **Read:** [The Rust Book — Ch. 8 (Collections)](https://doc.rust-lang.org/book/ch08-00-common-collections.html) & [Ch. 13 (Iterators & Closures)](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- **Read:** [`std::collections` Module Docs](https://doc.rust-lang.org/std/collections/index.html)
- **Watch:** [Jon Gjengset (`@jonhoo`)](https://www.youtube.com/@jonhoo) — *Crust of Rust: Iterators*

## Run Tests

```bash
cargo test -p collections-iterators
```
