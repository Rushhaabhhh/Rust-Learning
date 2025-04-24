//! `Option<T>` and `Result<T, E>` combinator pipelines and `?` propagation.
//!
//! Mental Model:
//! Absence in safe Rust APIs (`Option`) and recoverable failure
//! (`Result`) are ordinary enums in the type system, composable via zero-cost combinators:
//! - `map`: transform the inner value (`T -> U`)
//! - `and_then` (flatMap): chain another fallible operation (`T -> Option<U>` / `Result<U, E>`)
//! - `ok_or_else`: lazily convert `Option<T>` into `Result<T, E>` (avoids allocating `E` on `Some`)
//! - `transpose`: flip `Option<Result<T, E>>` <-> `Result<Option<T>, E>`

use std::collections::HashMap;

/// Parses an optional port string from an env-like map using `transpose()`:
/// - Missing key -> `Ok(None)` (not an error; caller can pick a default)
/// - Invalid integer -> `Err(...)` (explicit configuration error)
/// - Valid integer -> `Ok(Some(port))`
pub fn parse_optional_port(env: &HashMap<&str, &str>, key: &str) -> Result<Option<u16>, String> {
    env.get(key)
        .map(|raw| {
            raw.trim()
                .parse::<u16>()
                .map_err(|e| format!("invalid port for {key} ({raw:?}): {e}"))
        })
        .transpose()
}

/// Chains `ok_or_else`, `and_then`, and `?` to parse `"host:port"` cleanly.
pub fn parse_host_port(spec: &str) -> Result<(String, u16), String> {
    let (host, port_str) = spec
        .split_once(':')
        .ok_or_else(|| format!("missing ':' in endpoint {spec:?}"))?;

    let host = host.trim();
    if host.is_empty() {
        return Err(String::from("empty host"));
    }

    let port = port_str
        .trim()
        .parse::<u16>()
        .map_err(|e| format!("invalid port {port_str:?}: {e}"))
        .and_then(|port| {
            if port == 0 {
                Err(String::from("port must be non-zero"))
            } else {
                Ok(port)
            }
        })?;
    Ok((host.to_string(), port))
}

/// Uses `map` and `filter` to normalize a non-empty username of up to 32 bytes.
pub fn normalize_username(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 32)
        .map(|s| s.to_ascii_lowercase())
}

/// Demonstrates collecting `Iterator<Item = Result<T, E>>` directly into `Result<Vec<T>, E>`:
/// short-circuits on the FIRST error!
pub fn parse_all_u32(inputs: &[&str]) -> Result<Vec<u32>, String> {
    inputs
        .iter()
        .map(|s| {
            s.trim()
                .parse::<u32>()
                .map_err(|e| format!("failed to parse {s:?}: {e}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose_distinguishes_absent_key_from_invalid_value() {
        let mut env = HashMap::new();
        assert_eq!(parse_optional_port(&env, "PORT"), Ok(None));

        env.insert("PORT", "8080");
        assert_eq!(parse_optional_port(&env, "PORT"), Ok(Some(8080)));

        env.insert("PORT", "not_a_port");
        assert!(parse_optional_port(&env, "PORT").is_err());
    }

    #[test]
    fn host_port_pipeline_validates_all_failure_modes() {
        assert_eq!(
            parse_host_port("localhost:5432"),
            Ok((String::from("localhost"), 5432))
        );
        assert!(parse_host_port("localhost").is_err());
        assert!(parse_host_port(":5432").is_err());
        assert!(parse_host_port("localhost:0").is_err());
        assert!(parse_host_port("localhost:99999").is_err());
    }

    #[test]
    fn normalize_username_filters_and_transforms() {
        assert_eq!(
            normalize_username(Some("  Alice_99 ")),
            Some("alice_99".into())
        );
        assert_eq!(normalize_username(Some("   ")), None);
        assert_eq!(normalize_username(None), None);
    }

    #[test]
    fn collect_into_result_short_circuits_on_first_error() {
        assert_eq!(parse_all_u32(&["1", " 20 ", "300"]), Ok(vec![1, 20, 300]));
        let err = parse_all_u32(&["1", "bad", "3"]).unwrap_err();
        assert!(err.contains("\"bad\""));
    }
}
