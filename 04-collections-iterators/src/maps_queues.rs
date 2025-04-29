//! `HashMap` Entry API, `BTreeMap` ordered range queries, `VecDeque` ring buffers,
//! and `BinaryHeap` priority queues (top-K extraction).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};

/// Word frequency counter using the single-lookup `Entry` API (`or_insert`),
/// avoiding hashing the key twice.
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_ascii_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// Groups items by key using `HashMap::entry().or_default()` — idiomatic Rust grouping.
pub fn group_by_first_char<'a>(words: &[&'a str]) -> HashMap<char, Vec<&'a str>> {
    let mut groups: HashMap<char, Vec<&'a str>> = HashMap::new();
    for &word in words {
        if let Some(ch) = word.chars().next() {
            groups.entry(ch).or_default().push(word);
        }
    }
    groups
}

/// Ordered time-series lookup using `BTreeMap::range(start..=end)` in $O(\log n + k)$.
pub fn sum_events_in_window(series: &BTreeMap<u64, i64>, start_ts: u64, end_ts: u64) -> i64 {
    if start_ts > end_ts {
        return 0;
    }
    series.range(start_ts..=end_ts).map(|(_, &v)| v).sum()
}

/// Fixed-capacity ring buffer backed by `VecDeque<T>`: evicts oldest item in $O(1)$.
#[derive(Debug)]
pub struct RingBuffer<T> {
    cap: usize,
    buf: VecDeque<T>,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            cap: capacity.max(1),
            buf: VecDeque::with_capacity(capacity.max(1)),
        }
    }

    pub fn push(&mut self, value: T) -> Option<T> {
        let evicted = if self.buf.len() == self.cap {
            self.buf.pop_front()
        } else {
            None
        };
        self.buf.push_back(value);
        evicted
    }

    pub fn items(&self) -> Vec<&T> {
        self.buf.iter().collect()
    }
}

/// Returns up to `k` values in descending order using a bounded min-heap.
pub fn top_k_largest(nums: &[i32], k: usize) -> Vec<i32> {
    let k = k.min(nums.len());
    if k == 0 {
        return Vec::new();
    }
    let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::with_capacity(k);
    for &value in nums {
        if min_heap.len() < k {
            min_heap.push(Reverse(value));
        } else if let Some(mut smallest) = min_heap.peek_mut() {
            if value > smallest.0 {
                *smallest = Reverse(value);
            }
        }
    }
    let mut result: Vec<i32> = min_heap.into_iter().map(|Reverse(v)| v).collect();
    result.sort_unstable_by(|a, b| b.cmp(a));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_frequencies_counts_case_insensitively() {
        let freq = word_frequencies("Rust is fast, safe, and Rust is fun!");
        assert_eq!(freq.get("rust"), Some(&2));
        assert_eq!(freq.get("is"), Some(&2));
        assert_eq!(freq.get("fast"), Some(&1));
    }

    #[test]
    fn group_by_first_char_uses_entry_or_default() {
        let grouped = group_by_first_char(&["alpha", "ant", "beta", "cargo"]);
        assert_eq!(grouped[&'a'], vec!["alpha", "ant"]);
        assert_eq!(grouped[&'b'], vec!["beta"]);
    }

    #[test]
    fn btreemap_supports_ordered_range_queries() {
        let series = BTreeMap::from([(10, 5), (20, 15), (30, 25), (40, 35)]);
        assert_eq!(sum_events_in_window(&series, 15, 35), 40);
        assert_eq!(sum_events_in_window(&series, 50, 10), 0);
    }

    #[test]
    fn ring_buffer_evicts_oldest_on_overflow() {
        let mut rb = RingBuffer::new(3);
        assert_eq!(rb.push(1), None);
        assert_eq!(rb.push(2), None);
        assert_eq!(rb.push(3), None);
        assert_eq!(rb.push(4), Some(1));
        assert_eq!(rb.items(), vec![&2, &3, &4]);
    }

    #[test]
    fn top_k_largest_uses_min_heap_with_reverse() {
        assert_eq!(top_k_largest(&[5, 1, 9, 3, 7, 9, 2], 3), vec![9, 9, 7]);
        assert_eq!(top_k_largest(&[1, 2], 0), Vec::<i32>::new());
        assert_eq!(top_k_largest(&[1, 2], usize::MAX), vec![2, 1]);
    }
}
