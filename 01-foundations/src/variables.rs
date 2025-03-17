//! Variables, mutability, shadowing, `const` vs `static`, and scalar types.
//!
//! Key Takeaways:
//! - Bindings are immutable by default (`let x = 5;`); mutability is opt-in (`let mut`).
//! - Shadowing (`let x = ...`) creates a **new** binding and may change the type,
//!   unlike `mut` which only alters the value of the same typed slot.
//! - `const` is evaluated at compile time and inlined at every use site.
//! - `static` occupies a single fixed memory address for the entire `'static` lifetime.
//! - Rust's `char` is always a 4-byte Unicode Scalar Value (U+0000..=U+D7FF, U+E000..=U+10FFFF).

/// Compile-time constant: must carry an explicit type annotation and constant initializer.
pub const MAX_RETRY_ATTEMPTS: u8 = 5;

/// Static item: has a single fixed memory address across the whole program.
pub static APP_NAME: &str = "Rust-Learning";

/// Demonstrates shadowing by parsing raw text into its trimmed character count
/// without needing temporary names like `raw_str` / `raw_len`.
pub fn parse_trimmed_char_count(input: &str) -> usize {
    let input = input.trim(); // shadows `&str` with trimmed `&str`
    let input = input.chars().count(); // shadows `&str` with `usize` (type changed!)
    input
}

/// Demonstrates explicit numeric literals (decimal, hex, octal, binary, byte)
/// and visual underscores for readability.
pub fn literal_showcase() -> (u32, u32, u32, u32, u8) {
    let decimal = 98_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A'; // u8 only (ASCII 65)
    (decimal, hex, octal, binary, byte)
}

/// Demonstrates the difference between a character's UTF-8 byte length (`len_utf8`)
/// and its in-memory size as a Rust `char` (always 4 bytes).
pub fn char_metrics(c: char) -> (usize, usize) {
    (c.len_utf8(), std::mem::size_of::<char>())
}

/// Demonstrates floating-point precision checks (never use `==` blindly on floats).
pub fn approx_eq(a: f64, b: f64, epsilon: f64) -> bool {
    (a - b).abs() <= epsilon
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn shadowing_allows_type_change_while_keeping_immutability() {
        assert_eq!(parse_trimmed_char_count("   hello 🦀  "), 7);
    }

    #[test]
    fn numeric_literals_evaluate_to_expected_values() {
        assert_eq!(literal_showcase(), (98_222, 255, 63, 240, 65));
    }

    #[test]
    fn scalar_sizes_match_rust_guarantees() {
        assert_eq!(size_of::<bool>(), 1);
        assert_eq!(size_of::<u8>(), 1);
        assert_eq!(size_of::<i32>(), 4);
        assert_eq!(size_of::<f64>(), 8);
        assert_eq!(size_of::<char>(), 4);
        // Unit type `()` is a Zero-Sized Type (ZST) — 0 bytes at runtime!
        assert_eq!(size_of::<()>(), 0);
    }

    #[test]
    fn utf8_byte_length_differs_from_char_size() {
        assert_eq!(char_metrics('A'), (1, 4));
        assert_eq!(char_metrics('é'), (2, 4));
        assert_eq!(char_metrics('🦀'), (4, 4));
    }

    #[test]
    fn floating_point_uses_epsilon_comparison() {
        // Classic IEEE-754 quirk: 0.1 + 0.2 != 0.3 exactly
        assert_ne!(0.1_f64 + 0.2_f64, 0.3_f64);
        assert!(approx_eq(0.1 + 0.2, 0.3, 1e-12));
    }

    #[test]
    fn const_and_static_values_are_accessible() {
        assert_eq!(MAX_RETRY_ATTEMPTS, 5);
        assert_eq!(APP_NAME, "Rust-Learning");
    }
}
