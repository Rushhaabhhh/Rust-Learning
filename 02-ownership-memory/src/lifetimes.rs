//! Explicit lifetime annotations (`'a`), independent multi-lifetimes (`'a`, `'b`),
//! zero-copy borrowing structs, and the 3 Lifetime Elision Rules.
//!
//! Crucial Mental Model:
//! - Lifetimes NEVER change how long a value lives at runtime.
//! - Lifetimes are purely **compile-time relationships** proving to the borrow checker
//!   that returned references will never outlive the data they borrow from.

/// Output borrows from BOTH `x` and `y`, so the returned reference is valid only for
/// the shorter (intersection) of the two input lifetimes `'a`.
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

/// Independent lifetimes `'a` and `'b`: `delimiter` can be dropped immediately after
/// calling `split_before`, because the returned slice ONLY borrows from `haystack` (`'a`)!
#[allow(clippy::needless_lifetimes)] // Show both input lifetimes explicitly for the lesson.
pub fn split_before<'a, 'b>(haystack: &'a str, delimiter: &'b str) -> &'a str {
    match haystack.find(delimiter) {
        Some(idx) => &haystack[..idx],
        None => haystack,
    }
}

/// Zero-copy struct borrowing directly from an input document buffer.
/// An `Excerpt<'a>` cannot outlive the text it references.
#[derive(Debug, PartialEq, Eq)]
pub struct Excerpt<'a> {
    pub heading: &'a str,
    pub body: &'a str,
}

impl<'a> Excerpt<'a> {
    /// Parses `"Heading: Body"` into an `Excerpt<'a>` with zero heap allocations.
    pub fn parse(input: &'a str) -> Option<Self> {
        let (heading, body) = input.split_once(':')?;
        Some(Self {
            heading: heading.trim(),
            body: body.trim(),
        })
    }

    /// Elision Rule 3 in action: because `&self` is present, the return type `&str`
    /// automatically gets `&self`'s lifetime, while `announcement` gets its own lifetime.
    pub fn announce_and_heading(&self, announcement: &str) -> &str {
        let _ = announcement;
        self.heading
    }
}

/// Zero-copy streaming token scanner: mutably advances an internal cursor while
/// yielding slices tied to the underlying source lifetime `'a` (NOT `&mut self`'s lifetime!).
pub struct StrSplit<'a, 'b> {
    remainder: Option<&'a str>,
    delimiter: &'b str,
}

impl<'a, 'b> StrSplit<'a, 'b> {
    pub fn new(haystack: &'a str, delimiter: &'b str) -> Self {
        Self {
            remainder: Some(haystack),
            delimiter,
        }
    }
}

impl<'a> Iterator for StrSplit<'a, '_> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let remainder = self.remainder.as_mut()?;
        if let Some(idx) = remainder.find(self.delimiter) {
            let token = &remainder[..idx];
            *remainder = &remainder[idx + self.delimiter.len()..];
            Some(token)
        } else {
            self.remainder.take()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_binds_output_to_shorter_input_scope() {
        let outer = String::from("long string is long");
        {
            let inner = String::from("xyz");
            let res = longest(outer.as_str(), inner.as_str());
            assert_eq!(res, "long string is long");
        }
    }

    #[test]
    fn independent_lifetimes_allow_dropping_delimiter_early() {
        let haystack = String::from("user:admin:active");
        let first_part = {
            let temp_delim = String::from(":");
            split_before(&haystack, &temp_delim)
            // `temp_delim` is dropped here, yet `first_part` remains valid!
        };
        assert_eq!(first_part, "user");
    }

    #[test]
    fn zero_copy_excerpt_borrows_from_source() {
        let doc = String::from("Rust Lifetimes : Compile-time borrow relationships");
        let excerpt = Excerpt::parse(&doc).expect("valid excerpt");
        assert_eq!(excerpt.heading, "Rust Lifetimes");
        assert_eq!(excerpt.body, "Compile-time borrow relationships");
        assert_eq!(excerpt.announce_and_heading("info"), "Rust Lifetimes");
    }

    #[test]
    fn str_split_iterator_handles_trailing_delimiter() {
        let tokens: Vec<&str> = StrSplit::new("a,b,c,", ",").collect();
        assert_eq!(tokens, vec!["a", "b", "c", ""]);
    }
}
