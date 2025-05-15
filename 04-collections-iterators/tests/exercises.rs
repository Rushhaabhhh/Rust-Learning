//! Track 04 integration exercises combining collections, closures, and iterators.

use std::collections::BTreeMap;

use collections_iterators::closures::{count_matching, make_multiplier};
use collections_iterators::iterators::{checked_sum, Fibonacci, MyFlatten};
use collections_iterators::maps_queues::{
    sum_events_in_window, top_k_largest, word_frequencies, RingBuffer,
};

#[test]
fn log_analysis_pipeline_combines_maps_heaps_and_iterators() {
    let logs = [
        "INFO auth login ok",
        "ERROR db timeout retry",
        "ERROR db connection refused",
        "INFO orders created",
        "ERROR cache miss timeout",
    ];

    let error_count = count_matching(&logs, |line| line.starts_with("ERROR"));
    assert_eq!(error_count, 3);

    let all_text = logs.join(" ");
    let freqs = word_frequencies(&all_text);
    assert_eq!(freqs["error"], 3);
    assert_eq!(freqs["db"], 2);
    assert_eq!(freqs["timeout"], 2);
}

#[test]
fn composes_iterators_closures_and_ring_buffer() {
    let double = make_multiplier(2);
    let doubled_fibs: Vec<i32> = Fibonacci::new().take(6).map(|n| double(n as i32)).collect();
    assert_eq!(doubled_fibs, vec![0, 2, 2, 4, 6, 10]);

    let mut recent = RingBuffer::new(3);
    for val in &doubled_fibs {
        recent.push(*val);
    }
    assert_eq!(recent.items(), vec![&4, &6, &10]);

    let flattened: Vec<u64> = MyFlatten::new(vec![vec![10u64, 20], vec![30]].into_iter()).collect();
    assert_eq!(checked_sum(&flattened), Some(60));
    assert_eq!(top_k_largest(&[4, 1, 9, 2, 7], 2), vec![9, 7]);

    let ts = BTreeMap::from([(100, 2), (200, 4), (300, 8)]);
    assert_eq!(sum_events_in_window(&ts, 100, 250), 6);
}
