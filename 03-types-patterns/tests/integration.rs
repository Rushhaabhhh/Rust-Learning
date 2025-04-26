//! Integration tests combining Track 03's builders, enums, combinators, and custom errors.

use std::error::Error;
use std::num::NonZeroU64;

use types_patterns::custom_errors::{parse_config_str, AppConfigError};
use types_patterns::enums_matching::{extract_authorized_cents, PaymentState};
use types_patterns::option_result::parse_host_port;
use types_patterns::structs_builders::{Millis, ServerConfig};

/// Demonstrates application-level `Box<dyn Error>` erasing multiple concrete error types
/// (`AppConfigError` and `String`-based errors) via `?`.
fn bootstrap_server_from_raw(
    config_text: &str,
    bind_spec: &str,
) -> Result<ServerConfig, Box<dyn Error>> {
    let parsed = parse_config_str(config_text)?;
    let (host, port) = parse_host_port(bind_spec)?;

    let cfg = ServerConfig::builder()
        .host(host)
        .port(port)
        .max_connections(usize::from(parsed.workers) * 128)
        .read_timeout(Millis(3_000))
        .build()?;

    Ok(cfg)
}

#[test]
fn end_to_end_config_and_builder_bootstrap() {
    let raw = "service = orders\nport = 8080\nworkers = 8\n";
    let cfg = bootstrap_server_from_raw(raw, "0.0.0.0:9000").expect("bootstrap succeeds");
    assert_eq!(cfg.socket_addr(), "0.0.0.0:9000");
    assert_eq!(cfg.max_connections, 1024);
}

#[test]
fn downcast_boxed_error_back_to_concrete_domain_error() {
    let err = bootstrap_server_from_raw("port = 8080\n", "127.0.0.1:8080").unwrap_err();
    let concrete = err
        .downcast_ref::<AppConfigError>()
        .expect("should downcast to AppConfigError");
    assert!(matches!(
        concrete,
        AppConfigError::MissingField { key: "service" }
    ));
}

#[test]
fn payment_state_machine_transitions() {
    let auth = PaymentState::Authorized {
        auth_code: "OK-1".into(),
        amount_cents: 2500,
    };
    assert_eq!(extract_authorized_cents(&auth), Some(2500));

    let refunded = PaymentState::Refunded {
        transaction_id: NonZeroU64::new(77).unwrap(),
        reason: "customer_request".into(),
    };
    assert!(refunded.is_terminal());
    assert_eq!(refunded.summary(), "refunded:77:customer_request");
}

#[test]
fn invalid_input_returns_a_recoverable_error() {
    let error = parse_config_str("service = orders\nport = invalid\n").unwrap_err();
    assert!(matches!(
        error,
        AppConfigError::InvalidNumber { key: "port", .. }
    ));
    assert!(error.source().is_some());
}

#[test]
#[should_panic(expected = "built-in configuration invariant")]
fn violated_internal_invariant_can_panic() {
    const BUILT_IN_CONFIG: &str = "port = 8080\n";
    parse_config_str(BUILT_IN_CONFIG).expect("built-in configuration invariant");
}
