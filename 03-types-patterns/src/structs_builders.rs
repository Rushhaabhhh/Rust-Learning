//! Structs (named, tuple/newtype, unit-like), method receivers (`&self`, `&mut self`, `self`),
//! struct update syntax (`..`), and the idiomatic Builder pattern.

/// Tuple struct (Newtype pattern): wraps a primitive `u64` in a distinct compile-time type
/// with **zero runtime overhead**, preventing accidental mixing of Milliseconds and Seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Millis(pub u64);

/// Unit-like struct: Zero-Sized Type (0 bytes), useful as a marker or trait implementor.
#[derive(Debug, PartialEq, Eq)]
pub struct ProductionMarker;

/// Named-field configuration struct constructed via `ServerConfigBuilder`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub max_connections: usize,
    pub read_timeout: Millis,
    pub tls_enabled: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            max_connections: 1024,
            read_timeout: Millis(5_000),
            tls_enabled: false,
        }
    }
}

impl ServerConfig {
    /// Associated constructor returning a fluent consuming builder.
    pub fn builder() -> ServerConfigBuilder {
        ServerConfigBuilder {
            inner: ServerConfig::default(),
        }
    }

    /// Immutable receiver (`&self`): reads without taking ownership.
    pub fn socket_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// Mutable receiver (`&mut self`): mutates in place.
    pub fn enable_tls(&mut self) {
        self.tls_enabled = true;
    }

    /// Consuming receiver (`self`): transforms and takes ownership (cannot use old binding after).
    pub fn into_host(self) -> String {
        self.host
    }

    /// Demonstrates struct update syntax (`..base`) to clone defaults while overriding fields.
    pub fn with_port(base: ServerConfig, port: u16) -> Self {
        Self { port, ..base }
    }
}

/// Consuming Builder pattern: each setter takes `mut self` and returns `Self`,
/// enabling clean chained construction with validation in `build()`.
#[derive(Debug)]
pub struct ServerConfigBuilder {
    inner: ServerConfig,
}

impl ServerConfigBuilder {
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.inner.host = host.into();
        self
    }

    pub fn port(mut self, port: u16) -> Self {
        self.inner.port = port;
        self
    }

    pub fn max_connections(mut self, max: usize) -> Self {
        self.inner.max_connections = max;
        self
    }

    pub fn read_timeout(mut self, timeout: Millis) -> Self {
        self.inner.read_timeout = timeout;
        self
    }

    pub fn tls(mut self, enabled: bool) -> Self {
        self.inner.tls_enabled = enabled;
        self
    }

    pub fn build(self) -> Result<ServerConfig, &'static str> {
        if self.inner.host.trim().is_empty() {
            return Err("host cannot be empty");
        }
        if self.inner.max_connections == 0 {
            return Err("max_connections must be > 0");
        }
        Ok(self.inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_constructs_validated_config() {
        let mut cfg = ServerConfig::builder()
            .host("0.0.0.0")
            .port(3000)
            .max_connections(500)
            .read_timeout(Millis(2_500))
            .build()
            .expect("valid server config");

        assert_eq!(cfg.socket_addr(), "0.0.0.0:3000");
        assert!(!cfg.tls_enabled);
        cfg.enable_tls();
        assert!(cfg.tls_enabled);

        let moved_host = cfg.into_host();
        assert_eq!(moved_host, "0.0.0.0");
    }

    #[test]
    fn builder_rejects_invalid_invariants() {
        assert_eq!(
            ServerConfig::builder().host("  ").build(),
            Err("host cannot be empty")
        );
        assert_eq!(
            ServerConfig::builder().max_connections(0).build(),
            Err("max_connections must be > 0")
        );
    }

    #[test]
    fn struct_update_and_zst_sizes() {
        let base = ServerConfig::default();
        let overridden = ServerConfig::with_port(base, 9090);
        assert_eq!(overridden.port, 9090);
        assert_eq!(overridden.host, "127.0.0.1");
        assert_eq!(std::mem::size_of::<ProductionMarker>(), 0);
        assert_eq!(std::mem::size_of::<Millis>(), std::mem::size_of::<u64>());
    }
}
