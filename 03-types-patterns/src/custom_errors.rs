//! Idiomatic library error hierarchy implementing `Debug`, `Display`,
//! `std::error::Error` (with `source()` chaining), and `From<E>` for seamless `?`.
//!
//! Note: In production apps, crates like `thiserror` generate these exact `Display`,
//! `Error`, and `From` impls via derive macros. Writing them by hand here shows you
//! 100% of what `thiserror` expands to under the hood.

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::path::Path;

#[derive(Debug)]
pub enum AppConfigError {
    Io(io::Error),
    MissingField {
        key: &'static str,
    },
    InvalidNumber {
        key: &'static str,
        source: ParseIntError,
    },
    OutOfRange {
        key: &'static str,
        value: u16,
        min: u16,
        max: u16,
    },
}

impl fmt::Display for AppConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppConfigError::Io(err) => write!(f, "failed to read config file: {err}"),
            AppConfigError::MissingField { key } => {
                write!(f, "missing required config field `{key}`")
            }
            AppConfigError::InvalidNumber { key, source } => {
                write!(f, "invalid numeric value for `{key}`: {source}")
            }
            AppConfigError::OutOfRange {
                key,
                value,
                min,
                max,
            } => write!(
                f,
                "config `{key}`={value} out of allowed range [{min}..={max}]"
            ),
        }
    }
}

impl Error for AppConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppConfigError::Io(err) => Some(err),
            AppConfigError::InvalidNumber { source, .. } => Some(source),
            AppConfigError::MissingField { .. } | AppConfigError::OutOfRange { .. } => None,
        }
    }
}

/// Implementing `From<io::Error>` allows `?` on `std::fs::read_to_string(...)` to convert
/// automatically into `AppConfigError::Io`.
impl From<io::Error> for AppConfigError {
    fn from(err: io::Error) -> Self {
        AppConfigError::Io(err)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedAppConfig {
    pub service_name: String,
    pub port: u16,
    pub workers: u16,
}

/// Parses a `key=value` configuration string into a validated `ParsedAppConfig`.
pub fn parse_config_str(input: &str) -> Result<ParsedAppConfig, AppConfigError> {
    let mut service_name = None;
    let mut port_raw = None;
    let mut workers_raw = None;

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            match k.trim() {
                "service" => service_name = Some(v.trim().to_string()),
                "port" => port_raw = Some(v.trim()),
                "workers" => workers_raw = Some(v.trim()),
                _ => {}
            }
        }
    }

    let service_name = service_name
        .filter(|s| !s.is_empty())
        .ok_or(AppConfigError::MissingField { key: "service" })?;

    let port_str = port_raw.ok_or(AppConfigError::MissingField { key: "port" })?;
    let port: u16 = port_str
        .parse()
        .map_err(|source| AppConfigError::InvalidNumber {
            key: "port",
            source,
        })?;
    if port < 1024 {
        return Err(AppConfigError::OutOfRange {
            key: "port",
            value: port,
            min: 1024,
            max: u16::MAX,
        });
    }

    let workers: u16 = match workers_raw {
        Some(raw) => raw
            .parse()
            .map_err(|source| AppConfigError::InvalidNumber {
                key: "workers",
                source,
            })?,
        None => 4,
    };
    if !(1..=64).contains(&workers) {
        return Err(AppConfigError::OutOfRange {
            key: "workers",
            value: workers,
            min: 1,
            max: 64,
        });
    }

    Ok(ParsedAppConfig {
        service_name,
        port,
        workers,
    })
}

/// Loads and parses a config file from disk, chaining `io::Error` via `?`.
pub fn load_config_file(path: &Path) -> Result<ParsedAppConfig, AppConfigError> {
    let contents = std::fs::read_to_string(path)?; // automatic From<io::Error>!
    parse_config_str(&contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_config_with_default_workers() {
        let raw = "# app config\nservice = auth-api\nport = 8080\n";
        let cfg = parse_config_str(raw).expect("valid config");
        assert_eq!(
            cfg,
            ParsedAppConfig {
                service_name: "auth-api".into(),
                port: 8080,
                workers: 4,
            }
        );
    }

    #[test]
    fn exposes_structured_variants_and_error_source_chain() {
        let err = parse_config_str("service = api\nport = nope\n").unwrap_err();
        assert!(matches!(
            err,
            AppConfigError::InvalidNumber { key: "port", .. }
        ));
        assert!(err.source().is_some());
        assert!(err.to_string().contains("invalid numeric value for `port`"));
    }

    #[test]
    fn validates_missing_and_out_of_range_fields() {
        let missing = parse_config_str("port = 8080\n").unwrap_err();
        assert!(matches!(
            missing,
            AppConfigError::MissingField { key: "service" }
        ));

        let privileged = parse_config_str("service = api\nport = 80\n").unwrap_err();
        assert!(matches!(
            privileged,
            AppConfigError::OutOfRange {
                key: "port",
                value: 80,
                ..
            }
        ));
    }

    #[test]
    fn load_config_file_wraps_io_error_with_source() {
        let err =
            load_config_file(Path::new("/definitely/missing/rust_learning.conf")).unwrap_err();
        assert!(matches!(err, AppConfigError::Io(_)));
        assert!(err.source().is_some());
    }
}
