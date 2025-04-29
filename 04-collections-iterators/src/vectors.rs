//! `Vec<T>` memory layout, geometric growth, preallocation (`with_capacity`),
//! `swap_remove` ($O(1)$) vs `remove` ($O(n)$), `retain`, `drain`, and `windows`.

/// Tracks how many heap reallocations occur while pushing `count` items into a
/// default `Vec::new()` vs a preallocated `Vec::with_capacity(count)`.
pub fn count_reallocations(count: usize, preallocate: bool) -> usize {
    let mut v: Vec<usize> = if preallocate {
        Vec::with_capacity(count)
    } else {
        Vec::new()
    };
    let mut reallocs = 0;
    let mut prev_cap = v.capacity();
    for i in 0..count {
        v.push(i);
        if v.capacity() != prev_cap {
            reallocs += 1;
            prev_cap = v.capacity();
        }
    }
    reallocs
}

/// Removes an element in $O(1)$ time by swapping the last element into `index`
/// (use when element order does not matter, e.g., active connection registries).
pub fn fast_unordered_remove<T>(items: &mut Vec<T>, index: usize) -> Option<T> {
    if index < items.len() {
        Some(items.swap_remove(index))
    } else {
        None
    }
}

/// Computes moving averages over a slice using zero-allocation `slice::windows`.
pub fn moving_averages(samples: &[f64], window: usize) -> Vec<f64> {
    if window == 0 || window > samples.len() {
        return Vec::new();
    }
    samples
        .windows(window)
        .map(|w| w.iter().sum::<f64>() / window as f64)
        .collect()
}

/// Splits a vector in-place by draining a range and retaining only even elements.
pub fn filter_in_place_evens(nums: &mut Vec<i32>) {
    nums.retain(|n| n % 2 == 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_capacity_eliminates_heap_reallocations() {
        assert_eq!(count_reallocations(1_000, true), 0);
        assert!(count_reallocations(1_000, false) > 0);
    }

    #[test]
    fn swap_remove_is_o1_and_preserves_remaining_elements() {
        let mut v = vec!["a", "b", "c", "d"];
        assert_eq!(fast_unordered_remove(&mut v, 1), Some("b"));
        assert_eq!(v, vec!["a", "d", "c"]);
        assert_eq!(fast_unordered_remove(&mut v, 99), None);
    }

    #[test]
    fn windows_computes_sliding_averages_without_extra_slices() {
        assert_eq!(
            moving_averages(&[2.0, 4.0, 6.0, 8.0], 2),
            vec![3.0, 5.0, 7.0]
        );
        assert!(moving_averages(&[1.0], 3).is_empty());
    }

    #[test]
    fn retain_filters_in_place_without_allocating_new_vec() {
        let mut nums = vec![1, 2, 3, 4, 5, 6];
        let ptr_before = nums.as_ptr();
        filter_in_place_evens(&mut nums);
        assert_eq!(nums, vec![2, 4, 6]);
        assert_eq!(nums.as_ptr(), ptr_before);
    }
}
