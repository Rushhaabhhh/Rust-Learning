//! Custom `Iterator` implementations, lazy adapters, `DoubleEndedIterator`,
//! `fold` / `try_fold`, and zero-cost functional pipelines.
//!
//! Mental Model:
//! Rust iterators are **lazy** and **zero-cost**: chaining `.iter().filter(...).map(...).take(...)`
//! does not allocate intermediate vectors. The optimizer can combine the adapters into a loop.

/// Yields all Fibonacci values that fit in `u64`, then stays exhausted.
pub struct Fibonacci {
    curr: Option<u64>,
    next: Option<u64>,
}

impl Fibonacci {
    pub fn new() -> Self {
        Self {
            curr: Some(0),
            next: Some(1),
        }
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.curr?;
        self.curr = self.next;
        self.next = self.next.and_then(|next| current.checked_add(next));
        Some(current)
    }
}

/// Custom generic iterator adapter (inspired by Jon Gjengset's *Crust of Rust: Iterators*)
/// that flattens any nested `Iterator` of `IntoIterator`s, supporting both forward (`next`)
/// and reverse (`next_back`) iteration via `DoubleEndedIterator`.
pub struct MyFlatten<O>
where
    O: Iterator,
    O::Item: IntoIterator,
{
    outer: O,
    front_iter: Option<<O::Item as IntoIterator>::IntoIter>,
    back_iter: Option<<O::Item as IntoIterator>::IntoIter>,
}

impl<O> MyFlatten<O>
where
    O: Iterator,
    O::Item: IntoIterator,
{
    pub fn new(iter: O) -> Self {
        Self {
            outer: iter,
            front_iter: None,
            back_iter: None,
        }
    }
}

impl<O> Iterator for MyFlatten<O>
where
    O: Iterator,
    O::Item: IntoIterator,
{
    type Item = <O::Item as IntoIterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(ref mut front) = self.front_iter {
                if let Some(item) = front.next() {
                    return Some(item);
                }
                self.front_iter = None;
            }
            match self.outer.next() {
                Some(next_inner) => self.front_iter = Some(next_inner.into_iter()),
                None => return self.back_iter.as_mut()?.next(),
            }
        }
    }
}

impl<O> DoubleEndedIterator for MyFlatten<O>
where
    O: DoubleEndedIterator,
    O::Item: IntoIterator,
    <O::Item as IntoIterator>::IntoIter: DoubleEndedIterator,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(ref mut back) = self.back_iter {
                if let Some(item) = back.next_back() {
                    return Some(item);
                }
                self.back_iter = None;
            }
            match self.outer.next_back() {
                Some(prev_inner) => self.back_iter = Some(prev_inner.into_iter()),
                None => return self.front_iter.as_mut()?.next_back(),
            }
        }
    }
}

/// Demonstrates `try_fold`: accumulates a checked sum and short-circuits on overflow.
pub fn checked_sum(nums: &[u64]) -> Option<u64> {
    nums.iter().try_fold(0u64, |acc, &x| acc.checked_add(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci_iterator_yields_expected_prefix() {
        let first_eight: Vec<u64> = Fibonacci::new().take(8).collect();
        assert_eq!(first_eight, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }

    #[test]
    fn fibonacci_yields_the_last_representable_value_before_exhaustion() {
        let mut sequence = Fibonacci::new();
        assert_eq!(sequence.nth(93), Some(12_200_160_415_121_876_738));
        assert_eq!(sequence.next(), None);
        assert_eq!(sequence.next(), None);
    }

    #[test]
    fn my_flatten_supports_forward_and_double_ended_iteration() {
        let nested = vec![vec![1, 2], vec![], vec![3, 4, 5]];
        let forward: Vec<i32> = MyFlatten::new(nested.clone().into_iter()).collect();
        assert_eq!(forward, vec![1, 2, 3, 4, 5]);

        let backward: Vec<i32> = MyFlatten::new(nested.into_iter()).rev().collect();
        assert_eq!(backward, vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn my_flatten_handles_alternating_front_and_back_pulls() {
        let mut iter = MyFlatten::new(vec![vec![1, 2], vec![3, 4]].into_iter());
        assert_eq!(iter.next(), Some(1));
        assert_eq!(iter.next_back(), Some(4));
        assert_eq!(iter.next(), Some(2));
        assert_eq!(iter.next_back(), Some(3));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next_back(), None);
    }

    #[test]
    fn try_fold_short_circuits_on_overflow() {
        assert_eq!(checked_sum(&[10, 20, 30]), Some(60));
        assert_eq!(checked_sum(&[u64::MAX, 1]), None);
    }
}
