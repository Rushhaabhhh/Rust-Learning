//! Borrowing rules (Aliasing XOR Mutability), Non-Lexical Lifetimes (NLL),
//! disjoint struct field borrows, reborrowing, and `split_at_mut`.

#[derive(Debug, PartialEq, Eq)]
pub struct Metrics {
    pub requests: u64,
    pub errors: u64,
    pub label: String,
}

impl Metrics {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            requests: 0,
            errors: 0,
            label: label.into(),
        }
    }
}

/// Demonstrates Non-Lexical Lifetimes (NLL): immutable borrows end at their last use,
/// immediately allowing an exclusive `&mut` borrow in the same lexical block.
pub fn nll_read_then_mutate(data: &mut Vec<i32>) -> (usize, i32) {
    let len_before = data.len(); // shared borrow `&*data` starts & ends here
    let first = data.first().copied().unwrap_or(0); // shared borrow ends here

    // Because no shared borrow is still alive, `&mut` succeeds immediately.
    data.push(first + 10);
    (len_before, *data.last().unwrap())
}

/// Demonstrates disjoint struct field borrows: Rust tracks borrows per field,
/// so mutating `requests` while reading `label` simultaneously is completely safe.
pub fn increment_with_tag(metrics: &mut Metrics) -> String {
    let req_ref: &mut u64 = &mut metrics.requests;
    let label_ref: &str = &metrics.label;
    *req_ref += 1;
    format!("{label_ref}:{}", *req_ref)
}

/// Demonstrates `slice::split_at_mut`: safely produces two non-overlapping `&mut [T]`
/// views into a single slice (impossible to do with plain indexing without `split_at_mut`).
pub fn swap_halves_and_add(slice: &mut [i32], delta: i32) {
    let mid = slice.len() / 2;
    let (left, right) = slice.split_at_mut(mid);
    for (l, r) in left.iter_mut().zip(right.iter_mut()) {
        std::mem::swap(l, r);
        *l += delta;
        *r += delta;
    }
}

/// Demonstrates explicit reborrowing: passing `&mut *r` temporarily lends out a mutable
/// reference without moving the outer `&mut` binding permanently.
pub fn add_twice(target: &mut i32, delta: i32) {
    fn add_once(x: &mut i32, d: i32) {
        *x += d;
    }
    // Rust automatically reborrows `target` as `&mut *target` here:
    add_once(target, delta);
    add_once(target, delta);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nll_permits_mutating_after_last_shared_use() {
        let mut nums = vec![5, 10];
        assert_eq!(nll_read_then_mutate(&mut nums), (2, 15));
        assert_eq!(nums, vec![5, 10, 15]);
    }

    #[test]
    fn disjoint_struct_fields_borrow_independently() {
        let mut m = Metrics::new("checkout");
        assert_eq!(increment_with_tag(&mut m), "checkout:1");
        assert_eq!(increment_with_tag(&mut m), "checkout:2");
        assert_eq!(m.errors, 0);
    }

    #[test]
    fn split_at_mut_safely_mutates_disjoint_sub_slices() {
        let mut buf = [1, 2, 10, 20];
        swap_halves_and_add(&mut buf, 1);
        assert_eq!(buf, [11, 21, 2, 3]);
    }

    #[test]
    fn reborrowing_preserves_outer_mutable_reference() {
        let mut total = 10;
        add_twice(&mut total, 5);
        assert_eq!(total, 20);
    }
}
