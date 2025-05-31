//! Compile-Time **Type-State Pattern** using Zero-Sized Type markers & `PhantomData<S>`.
//!
//! Why Type-State is a Rust superpower:
//! Instead of checking `if !self.authenticated { return Err(...) }` at runtime,
//! each state (`Draft` -> `Authenticated` -> `Dispatched`) is its own zero-byte type.
//! - Calling `.dispatch()` on a `Draft` request is a **compile error**, not a runtime crash.
//! - Consuming `self` in state transitions ensures you can never re-send a `Dispatched` request.
//! - `PhantomData<S>` occupies **0 bytes** at runtime!
//!
//! A draft request cannot be dispatched:
//!
//! ```compile_fail,E0599
//! use generics_traits::typestate::ApiRequest;
//! ApiRequest::new("/v1/orders", "{}").dispatch();
//! ```
//!
//! Dispatch consumes the authenticated request:
//!
//! ```compile_fail,E0382
//! use generics_traits::typestate::ApiRequest;
//! let request = ApiRequest::new("/v1/orders", "{}").sign("example-token").unwrap();
//! let _ = request.dispatch();
//! let _ = request.dispatch();
//! ```

use std::marker::PhantomData;

/// Zero-Sized State Markers (0 bytes each).
pub struct Draft;
pub struct Authenticated;
pub struct Dispatched;

pub struct ApiRequest<State> {
    endpoint: String,
    payload: String,
    auth_header: Option<String>,
    _state: PhantomData<State>,
}

impl ApiRequest<Draft> {
    pub fn new(endpoint: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            payload: payload.into(),
            auth_header: None,
            _state: PhantomData,
        }
    }

    /// Consumes `ApiRequest<Draft>` and returns `ApiRequest<Authenticated>`.
    /// Notice: only `Draft` requests can be signed, and once signed the old `Draft` is gone!
    pub fn sign(self, bearer_token: &str) -> Result<ApiRequest<Authenticated>, &'static str> {
        if bearer_token.trim().is_empty() {
            return Err("bearer token cannot be empty");
        }
        Ok(ApiRequest {
            endpoint: self.endpoint,
            payload: self.payload,
            auth_header: Some(format!("Bearer {bearer_token}")),
            _state: PhantomData,
        })
    }
}

impl ApiRequest<Authenticated> {
    /// Only `Authenticated` requests expose `.dispatch()` — impossible to call on `Draft`!
    pub fn dispatch(self) -> (ApiRequest<Dispatched>, String) {
        let wire = format!(
            "POST {} | {} | {}",
            self.endpoint,
            self.auth_header.as_deref().unwrap_or(""),
            self.payload
        );
        let receipt = ApiRequest {
            endpoint: self.endpoint,
            payload: self.payload,
            auth_header: None,
            _state: PhantomData,
        };
        (receipt, wire)
    }
}

impl ApiRequest<Dispatched> {
    /// Only `Dispatched` requests expose an audit summary; `.dispatch()` is no longer callable.
    pub fn audit_endpoint(&self) -> &str {
        &self.endpoint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typestate_enforces_valid_request_lifecycle_at_compile_time() {
        let draft = ApiRequest::new("/v1/orders", r#"{"sku":"RUST-BOOK"}"#);
        let signed = draft.sign("example-token").expect("valid token");
        let (receipt, wire) = signed.dispatch();

        assert!(wire.contains("POST /v1/orders"));
        assert!(wire.contains("Bearer example-token"));
        assert_eq!(receipt.audit_endpoint(), "/v1/orders");
    }

    #[test]
    fn signing_rejects_empty_token() {
        let draft = ApiRequest::new("/v1/orders", "{}");
        assert!(draft.sign("   ").is_err());
    }

    #[test]
    fn phantom_data_adds_zero_runtime_overhead() {
        assert_eq!(
            std::mem::size_of::<ApiRequest<Draft>>(),
            std::mem::size_of::<ApiRequest<Authenticated>>()
        );
        assert_eq!(std::mem::size_of::<PhantomData<Draft>>(), 0);
    }
}
