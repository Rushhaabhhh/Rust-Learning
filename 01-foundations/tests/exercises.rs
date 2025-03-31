//! Integration tests & practice exercises for Track 01 (`foundations`).
//!
//! Files in `tests/` are compiled as external crates, verifying our public API
//! boundary and module re-exports exactly as downstream consumers see them.

use foundations::compound_types::{checked_buffer_size, inspect_u8_add};
use foundations::control_flow::{find_in_matrix, rate_latency_ms};
use foundations::modules_visibility::Account;
use foundations::variables::approx_eq;

/// Exercise 1: Convert Fahrenheit to Celsius without integer truncation traps.
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * (5.0 / 9.0)
}

/// Exercise 2: Iterative Fibonacci using `checked_add` so overflow returns `None`
/// instead of silently wrapping in release mode.
fn checked_fibonacci(n: u32) -> Option<u64> {
    if n == 0 {
        return Some(0);
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 1..n {
        let next = a.checked_add(b)?;
        a = b;
        b = next;
    }
    Some(b)
}

/// Exercise 3: Idiomatic tuple-`match` FizzBuzz without nested `if/else` ladders.
fn fizz_buzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _ => n.to_string(),
    }
}

/// Exercise 4: Sieve of Eratosthenes returning all primes `<= limit`.
fn primes_up_to(limit: usize) -> Vec<usize> {
    if limit < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    let mut p = 2;
    while p * p <= limit {
        if is_prime[p] {
            let mut multiple = p * p;
            while multiple <= limit {
                is_prime[multiple] = false;
                multiple += p;
            }
        }
        p += 1;
    }

    is_prime
        .iter()
        .enumerate()
        .filter_map(|(num, &prime)| if prime { Some(num) } else { None })
        .collect()
}

#[test]
fn verifies_public_crate_api_across_modules() {
    assert_eq!(checked_buffer_size(64, 16), Some(1024));
    assert_eq!(inspect_u8_add(255, 1).saturating, 255);
    assert_eq!(rate_latency_ms(400), "slow-exact-hundred");

    let matrix: [&[i32]; 2] = [&[3, 5], &[7, 9]];
    assert_eq!(find_in_matrix(&matrix, 7), Some((1, 0)));

    let mut account = Account::open("Rushabh", 500).expect("valid account");
    account.deposit(250);
    assert_eq!(account.withdraw(150), Ok(600));
}

#[test]
fn exercise_temperature_conversion() {
    assert!(approx_eq(fahrenheit_to_celsius(32.0), 0.0, 1e-9));
    assert!(approx_eq(fahrenheit_to_celsius(212.0), 100.0, 1e-9));
    assert!(approx_eq(fahrenheit_to_celsius(-40.0), -40.0, 1e-9));
}

#[test]
fn exercise_checked_fibonacci_detects_u64_overflow() {
    assert_eq!(checked_fibonacci(0), Some(0));
    assert_eq!(checked_fibonacci(10), Some(55));
    assert_eq!(checked_fibonacci(93), Some(12_200_160_415_121_876_738));
    // F(94) exceeds u64::MAX
    assert_eq!(checked_fibonacci(94), None);
}

#[test]
fn exercise_tuple_match_fizz_buzz() {
    let seq: Vec<String> = (1..=15).map(fizz_buzz).collect();
    assert_eq!(seq[2], "Fizz");
    assert_eq!(seq[4], "Buzz");
    assert_eq!(seq[14], "FizzBuzz");
    assert_eq!(seq[13], "14");
}

#[test]
fn exercise_sieve_of_eratosthenes() {
    assert_eq!(primes_up_to(1), Vec::<usize>::new());
    assert_eq!(primes_up_to(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
}
