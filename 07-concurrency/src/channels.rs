//! Message passing with `std::sync::mpsc` (Multi-Producer, Single-Consumer),
//! bounded `sync_channel` backpressure, and graceful shutdown by dropping senders.

use std::sync::mpsc;
use std::thread;

/// Spawns `producers` threads that each send `per_producer` values into a single receiver.
/// Dropping the original `tx` ensures `for val in rx` terminates cleanly once all workers exit.
pub fn fan_in_collect(producers: usize, per_producer: usize) -> Vec<(usize, usize)> {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::with_capacity(producers);

    for pid in 0..producers {
        let tx_clone = tx.clone();
        handles.push(thread::spawn(move || {
            for seq in 0..per_producer {
                tx_clone.send((pid, seq)).expect("receiver dropped early");
            }
        }));
    }
    // Critical: drop the original sender so `rx` sees EOF when all worker clones drop!
    drop(tx);

    let mut received: Vec<(usize, usize)> = rx.into_iter().collect();
    for h in handles {
        h.join().expect("producer panicked");
    }
    received.sort_unstable();
    received
}

/// Bounded `sync_channel` applies natural backpressure when the consumer is slower.
pub fn bounded_pipeline(items: Vec<i32>, bound: usize) -> Vec<i32> {
    let (tx, rx) = mpsc::sync_channel(bound.max(1));
    let producer = thread::spawn(move || {
        for item in items {
            tx.send(item * 2).expect("consumer alive");
        }
    });
    let output: Vec<i32> = rx.into_iter().collect();
    producer.join().expect("producer thread panicked");
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_in_terminates_cleanly_when_all_senders_drop() {
        let all = fan_in_collect(3, 4);
        assert_eq!(all.len(), 12);
        assert_eq!(all[0], (0, 0));
        assert_eq!(all[11], (2, 3));
    }

    #[test]
    fn bounded_sync_channel_preserves_fifo_order() {
        assert_eq!(
            bounded_pipeline(vec![1, 2, 3, 4, 5], 2),
            vec![2, 4, 6, 8, 10]
        );
    }
}
