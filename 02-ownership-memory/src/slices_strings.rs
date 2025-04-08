//! Slices (`&[T]`, `&str`), UTF-8 indexing safety, and `String` vs `&str`.
//!
//! Why Rust forbids `s[0]` on `String` / `&str`:
//! - Rust strings are strictly valid **UTF-8** byte sequences, where a single character
//!   occupies 1 to 4 bytes (`'A'` = 1B, `'é'` = 2B, `'ह'` = 3B, `'🦀'` = 4B).
//! - Indexing by integer `s[0]` would be either $O(1)$ wrong (a broken byte in the middle
//!   of a multi-byte character) or silently $O(n)$ (walking characters from index 0).
//! - Rust forces you to be explicit: `.bytes()`, `.chars()`, `.char_indices()`, or checked
//!   UTF-8 boundary slicing (`is_char_boundary`).

/// Idiomatic API rule: accept `&str` instead of `&String` so callers can pass
/// string literals, `&String` (via `Deref` coercion), or sub-slices with zero allocation.
pub fn first_word(text: &str) -> &str {
    let trimmed = text.trim_start();
    match trimmed.find(char::is_whitespace) {
        Some(idx) => &trimmed[..idx],
        None => trimmed,
    }
}

/// Safely truncates a UTF-8 string to at most `max_bytes` bytes without ever
/// panicking on a multi-byte character boundary.
pub fn safe_truncate_bytes(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Parses a `key=value` line into zero-copy slices borrowing directly from `line`.
pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    let k = k.trim();
    let v = v.trim();
    if k.is_empty() {
        return None;
    }
    Some((k, v))
}

/// Demonstrates why slice `&[T]` is a 16-byte fat pointer `(ptr, len)` on 64-bit platforms
/// while `String` is a 24-byte handle `(ptr, len, cap)`.
pub fn handle_sizes() -> (usize, usize, usize) {
    (
        std::mem::size_of::<&str>(),
        std::mem::size_of::<&[u8]>(),
        std::mem::size_of::<String>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_works_for_literals_and_owned_strings() {
        let owned = String::from("  rustaceans build fast systems");
        assert_eq!(first_word(&owned), "rustaceans");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn safe_truncate_never_splits_multibyte_utf8_characters() {
        let s = "hi🦀!"; // 'h'(1) + 'i'(1) + '🦀'(4) + '!'(1) = 7 bytes
        assert_eq!(s.len(), 7);
        assert_eq!(s.chars().count(), 4);

        // Byte 4 lands inside '🦀' (bytes 2..6), so safe truncation backs up to byte 2.
        assert_eq!(safe_truncate_bytes(s, 4), "hi");
        assert_eq!(safe_truncate_bytes(s, 6), "hi🦀");
        assert_eq!(safe_truncate_bytes(s, 20), "hi🦀!");
    }

    #[test]
    fn split_key_value_borrows_zero_copy_slices() {
        assert_eq!(split_key_value("  PORT = 8080  "), Some(("PORT", "8080")));
        assert_eq!(split_key_value("=missing_key"), None);
        assert_eq!(split_key_value("no_equals_sign"), None);
    }

    #[test]
    fn fat_pointer_and_string_handle_sizes() {
        let (str_ref, slice_ref, owned_string) = handle_sizes();
        let word = std::mem::size_of::<usize>();
        assert_eq!(str_ref, 2 * word);
        assert_eq!(slice_ref, 2 * word);
        assert_eq!(owned_string, 3 * word);
    }
}
