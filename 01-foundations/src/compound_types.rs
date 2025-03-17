//! Compound types (tuples & fixed-size arrays) and explicit integer overflow handling.
//!
//! Why integer overflow matters in systems Rust:
//! - In **debug** builds, `255u8 + 1` panics to catch bugs early.
//! - In **release** builds (`--release`), `255u8 + 1` wraps in two's complement to `0`.
//! - Production code should NEVER rely on accidental wrap-around; choose one of Rust's
//!   four explicit overflow strategies:
//!   1. `checked_*`     -> `Option<T>` (`None` on overflow — safest for accounting/sizes)
//!   2. `saturating_*`  -> clamps at `MIN`/`MAX` (great for graphics/audio/budgets)
//!   3. `wrapping_*`    -> deterministic two's-complement wrap (hashing, ring indices)
//!   4. `overflowing_*` -> `(wrapped_val, did_overflow)` (carry propagation / bigints)

/// Destructures a heterogeneous tuple `(host, port, tls_enabled)` into a URL string.
pub fn format_endpoint(endpoint: (&str, u16, bool)) -> String {
    let (host, port, use_tls) = endpoint;
    let scheme = if use_tls { "https" } else { "http" };
    format!("{scheme}://{host}:{port}")
}

/// Computes `(min, max, sum)` of a fixed-size stack array `[i32; 5]` without heap allocation.
pub fn array_stats(values: [i32; 5]) -> (i32, i32, i32) {
    let mut min = values[0];
    let mut max = values[0];
    let mut sum = 0;
    for v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
        sum += v;
    }
    (min, max, sum)
}

/// Demonstrates safe slice access (`get`) vs panicking indexing (`arr[i]`).
pub fn safe_get_u8(buf: &[u8], index: usize) -> Option<u8> {
    buf.get(index).copied()
}

/// Demonstrates all four explicit overflow strategies on `u8` addition.
#[derive(Debug, PartialEq, Eq)]
pub struct OverflowReport {
    pub checked: Option<u8>,
    pub saturating: u8,
    pub wrapping: u8,
    pub overflowing: (u8, bool),
}

pub fn inspect_u8_add(a: u8, b: u8) -> OverflowReport {
    OverflowReport {
        checked: a.checked_add(b),
        saturating: a.saturating_add(b),
        wrapping: a.wrapping_add(b),
        overflowing: a.overflowing_add(b),
    }
}

/// Computes total allocation bytes (`count * item_size`) safely using `checked_mul`.
pub fn checked_buffer_size(count: usize, item_size: usize) -> Option<usize> {
    count.checked_mul(item_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_tuple_endpoints() {
        assert_eq!(
            format_endpoint(("api.rust-lang.org", 443, true)),
            "https://api.rust-lang.org:443"
        );
        assert_eq!(
            format_endpoint(("127.0.0.1", 8080, false)),
            "http://127.0.0.1:8080"
        );
    }

    #[test]
    fn computes_stack_array_stats_and_zero_init() {
        let zeros = [0u8; 64]; // `[value; N]` repeats `value` N times on the stack
        assert_eq!(zeros.len(), 64);
        assert_eq!(array_stats([10, -3, 25, 0, 8]), (-3, 25, 40));
    }

    #[test]
    fn safe_get_avoids_out_of_bounds_panic() {
        let packet = [0xDE, 0xAD, 0xBE, 0xEF];
        assert_eq!(safe_get_u8(&packet, 2), Some(0xBE));
        assert_eq!(safe_get_u8(&packet, 99), None);
    }

    #[test]
    fn demonstrates_all_four_overflow_modes() {
        assert_eq!(
            inspect_u8_add(250, 10),
            OverflowReport {
                checked: None,
                saturating: 255,
                wrapping: 4,
                overflowing: (4, true),
            }
        );
        assert_eq!(
            inspect_u8_add(100, 20),
            OverflowReport {
                checked: Some(120),
                saturating: 120,
                wrapping: 120,
                overflowing: (120, false),
            }
        );
    }

    #[test]
    fn checked_buffer_size_catches_multiplication_overflow() {
        assert_eq!(checked_buffer_size(1024, 8), Some(8192));
        assert_eq!(checked_buffer_size(usize::MAX, 2), None);
    }
}
