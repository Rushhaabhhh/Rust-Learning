//! Closures and the `Fn` / `FnMut` / `FnOnce` trait hierarchy.
//!
//! Mental Model:
//! Every closure is compiled into a **unique anonymous struct** holding its captured
//! environment variables. The compiler automatically implements the *most general* traits
//! allowed by how the closure body uses those captures:
//! - `FnOnce` (takes `self`): callable at least once; may consume/move captured values.
//! - `FnMut`  (takes `&mut self`): callable multiple times; may mutate captured values.
//! - `Fn`     (takes `&self`): callable repeatedly via a shared reference. Cross-thread sharing also requires `Sync`.
//!
//! Trait hierarchy: `Fn: FnMut: FnOnce` (every `Fn` is also `FnMut` and `FnOnce`).
//! API Design Rule: accept the **weakest** bound you need (`FnOnce` > `FnMut` > `Fn`)
//! so callers have maximum flexibility!

/// Accepts `FnOnce`: can be called once, even with a closure that moves an owned `String` out.
pub fn run_once<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}

/// Accepts `FnMut`: invokes a stateful closure `times` times (e.g., accumulating counters).
pub fn repeat_mut<F>(times: usize, mut f: F)
where
    F: FnMut(usize),
{
    for i in 0..times {
        f(i);
    }
}

/// Accepts an `Fn` predicate callable repeatedly via a shared reference.
pub fn count_matching<T, F>(items: &[T], predicate: F) -> usize
where
    F: Fn(&T) -> bool,
{
    items.iter().filter(|item| predicate(item)).count()
}

/// Returns a closure via `impl Fn`: requires `move` so `factor` is moved into the closure's
/// anonymous struct instead of dangling on the stack frame of `make_multiplier`.
pub fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

/// Lazy memoizer caching a single expensive computation using `FnOnce` stored inside `Option`.
pub struct LazyOnce<T, F> {
    init: Option<F>,
    value: Option<T>,
}

impl<T, F: FnOnce() -> T> LazyOnce<T, F> {
    pub fn new(init: F) -> Self {
        Self {
            init: Some(init),
            value: None,
        }
    }

    pub fn get(&mut self) -> &T {
        if self.value.is_none() {
            let f = self.init.take().expect("initializer already consumed");
            self.value = Some(f());
        }
        self.value.as_ref().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnonce_allows_consuming_captured_owned_data() {
        let secret = String::from("one-time-token");
        let consumed = run_once(move || secret);
        assert_eq!(consumed, "one-time-token");
    }

    #[test]
    fn fnmut_mutates_captured_environment_across_calls() {
        let mut collected = Vec::new();
        repeat_mut(4, |i| collected.push(i * i));
        assert_eq!(collected, vec![0, 1, 4, 9]);
    }

    #[test]
    fn fn_and_returning_impl_fn() {
        let threshold = 10;
        assert_eq!(count_matching(&[5, 12, 18, 3, 25], |&x| x > threshold), 3);

        let triple = make_multiplier(3);
        assert_eq!(triple(7), 21);
        assert_eq!(triple(10), 30);
    }

    #[test]
    fn lazy_once_executes_initializer_exactly_once() {
        let mut calls = 0usize;
        let mut lazy = LazyOnce::new(|| {
            calls += 1;
            String::from("computed")
        });
        assert_eq!(lazy.get(), "computed");
        assert_eq!(lazy.get(), "computed");
        drop(lazy);
        assert_eq!(calls, 1);
    }
}
