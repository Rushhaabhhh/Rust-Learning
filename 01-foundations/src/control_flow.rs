//! Expression-oriented control flow: `if`, value-returning `loop`, loop labels,
//! ranges (`..` vs `..=`), and exhaustive `match` patterns with guards.
//!
//! Mental Model:
//! Unlike C/Java where `if` and `switch` are statements, Rust is **expression-oriented**:
//! `if`, `loop`, `match`, and `{ ... }` blocks all evaluate to a value. Every arm of an
//! `if` or `match` must evaluate to the same type.

/// `if` is an expression (no ternary `?:` operator needed in Rust).
pub fn classify_http_status(code: u16) -> &'static str {
    if (200..300).contains(&code) {
        "success"
    } else if (300..400).contains(&code) {
        "redirect"
    } else if (400..500).contains(&code) {
        "client_error"
    } else if (500..600).contains(&code) {
        "server_error"
    } else {
        "other"
    }
}

/// `loop` can return a value directly via `break <expr>;` — great for retry loops.
pub fn find_first_power_of_two_at_least(target: u64) -> u64 {
    let mut value = 1u64;
    loop {
        if value >= target {
            break value;
        }
        value = value.saturating_mul(2);
        if value == u64::MAX {
            break value;
        }
    }
}

/// Loop labels (`'rows:`) let `break` or `continue` target an outer loop cleanly
/// without boolean flags.
pub fn find_in_matrix(matrix: &[&[i32]], needle: i32) -> Option<(usize, usize)> {
    let mut found = None;
    'rows: for (r, row) in matrix.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == needle {
                found = Some((r, c));
                break 'rows;
            }
        }
    }
    found
}

/// Demonstrates inclusive ranges (`..=`), OR patterns (`|`), bindings (`@`), and guards (`if`).
pub fn rate_latency_ms(ms: u32) -> &'static str {
    match ms {
        0 => "instant",
        1..=50 => "fast",
        51..=200 => "acceptable",
        n @ 201..=1000 if n % 100 == 0 => "slow-exact-hundred",
        201..=1000 => "slow",
        _ => "timeout-risk",
    }
}

/// Demonstrates `while` vs `for` with exclusive (`..`) and inclusive (`..=`) ranges.
pub fn sum_inclusive(start: u32, end: u32) -> u32 {
    let mut total = 0;
    for n in start..=end {
        total += n;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_http_status_codes() {
        assert_eq!(classify_http_status(200), "success");
        assert_eq!(classify_http_status(301), "redirect");
        assert_eq!(classify_http_status(404), "client_error");
        assert_eq!(classify_http_status(503), "server_error");
        assert_eq!(classify_http_status(100), "other");
    }

    #[test]
    fn loop_returns_computed_power_of_two() {
        assert_eq!(find_first_power_of_two_at_least(1), 1);
        assert_eq!(find_first_power_of_two_at_least(20), 32);
        assert_eq!(find_first_power_of_two_at_least(64), 64);
    }

    #[test]
    fn labeled_loop_breaks_out_of_nested_search() {
        let grid: [&[i32]; 3] = [&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]];
        assert_eq!(find_in_matrix(&grid, 6), Some((1, 2)));
        assert_eq!(find_in_matrix(&grid, 42), None);
    }

    #[test]
    fn match_ranges_and_guards_evaluate_in_order() {
        assert_eq!(rate_latency_ms(0), "instant");
        assert_eq!(rate_latency_ms(25), "fast");
        assert_eq!(rate_latency_ms(150), "acceptable");
        assert_eq!(rate_latency_ms(500), "slow-exact-hundred");
        assert_eq!(rate_latency_ms(512), "slow");
        assert_eq!(rate_latency_ms(2500), "timeout-risk");
    }

    #[test]
    fn sums_inclusive_range() {
        assert_eq!(sum_inclusive(1, 10), 55);
        assert_eq!(sum_inclusive(5, 3), 0); // empty range yields 0 iterations
    }
}
