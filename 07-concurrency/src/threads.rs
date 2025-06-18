//! OS threads (`thread::spawn` + `move`) and **Scoped Threads** (`thread::scope`),
//! which safely borrow stack slices across threads without `Arc` because all scoped
//! threads are guaranteed to join before the scope returns!

use std::thread;

/// Parallel sum using `thread::scope`: borrows `&[i64]` directly from the caller's stack!
pub fn parallel_sum(data: &[i64], num_threads: usize) -> i64 {
    if data.is_empty() {
        return 0;
    }
    let workers = num_threads.max(1).min(data.len());
    let chunk_size = data.len().div_ceil(workers);

    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();

        handles
            .into_iter()
            .map(|h| h.join().expect("scoped worker panicked"))
            .sum()
    })
}

/// Standard `thread::spawn` requires `'static` ownership (`move` closure).
pub fn spawn_owned_transform(values: Vec<i32>, scale: i32) -> Vec<i32> {
    let handle = thread::spawn(move || values.into_iter().map(|v| v * scale).collect());
    handle.join().expect("transform thread panicked")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scoped_threads_borrow_stack_slice_for_parallel_sum() {
        let data: Vec<i64> = (1..=1_000).collect();
        assert_eq!(parallel_sum(&data, 4), 500_500);
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn owned_spawn_moves_vector_across_threads() {
        assert_eq!(spawn_owned_transform(vec![1, 2, 3], 10), vec![10, 20, 30]);
    }
}
