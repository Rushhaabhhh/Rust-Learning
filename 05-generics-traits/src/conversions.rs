//! Standard conversion traits: `From`/`Into`, `TryFrom`/`TryInto`, `AsRef`, `Deref`, and `Cow`.

use std::borrow::Cow;
use std::path::Path;

/// Simplified email-shaped value for demonstrating a fallible conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Email {
    type Error = &'static str;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        let Some((local, domain)) = trimmed.split_once('@') else {
            return Err("email must contain '@'");
        };
        if local.is_empty() || !domain.contains('.') {
            return Err("invalid email local or domain part");
        }
        Ok(Self(format!("{local}@{}", domain.to_ascii_lowercase())))
    }
}

/// Implementing `From<Email> for String` automatically grants `Into<String> for Email`!
impl From<Email> for String {
    fn from(email: Email) -> Self {
        email.0
    }
}

/// `AsRef<Path>` lets callers pass `&str`, `String`, `&Path`, or `PathBuf` ergonomically.
pub fn file_extension_lowercase(path: impl AsRef<Path>) -> Option<String> {
    path.as_ref()
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_ascii_lowercase())
}

/// **`Cow<'a, str>` (Clone-on-Write)**:
/// - If `input` contains no carriage returns or line feeds, returns `Cow::Borrowed(input)` (**0 allocations!**).
/// - Only allocates an owned `Cow::Owned(String)` when replacement is actually needed.
pub fn sanitize_log_line(input: &str) -> Cow<'_, str> {
    if !input.bytes().any(|b| b == b'\n' || b == b'\r') {
        return Cow::Borrowed(input);
    }
    let cleaned = input.replace(['\r', '\n'], " ");
    Cow::Owned(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn try_from_and_into_conversions_work_cleanly() {
        let email = Email::try_from("  Dev@Example.COM ").expect("valid email");
        assert_eq!(email.as_str(), "Dev@example.com");

        let owned: String = email.into();
        assert_eq!(owned, "Dev@example.com");

        assert!(Email::try_from("missing-at-sign").is_err());
        assert!(Email::try_from("bad@localhost").is_err());
    }

    #[test]
    fn as_ref_path_accepts_str_string_and_pathbuf() {
        assert_eq!(file_extension_lowercase("README.MD"), Some("md".into()));
        assert_eq!(
            file_extension_lowercase(String::from("src/main.rs")),
            Some("rs".into())
        );
        assert_eq!(
            file_extension_lowercase(PathBuf::from("/tmp/archive.TAR")),
            Some("tar".into())
        );
    }

    #[test]
    fn deref_coercion_borrows_a_string_as_str() {
        let owned = String::from("unchanged");
        // `sanitize_log_line` accepts `&str`; the call coerces `&String` via Deref.
        let borrowed = sanitize_log_line(&owned);
        assert!(matches!(borrowed, Cow::Borrowed("unchanged")));
    }

    #[test]
    fn cow_avoids_allocation_on_clean_inputs() {
        let clean = sanitize_log_line("GET /health 200 OK");
        assert!(matches!(clean, Cow::Borrowed(_)));
        assert_eq!(clean, "GET /health 200 OK");

        let dirty = sanitize_log_line("line1\nline2\r\n");
        assert!(matches!(dirty, Cow::Owned(_)));
        assert_eq!(dirty, "line1 line2  ");
    }
}
