//! Connection identity for one V-1-4K on the LAN.

/// `(host, port, password)` tuple that owns a single TCP connection.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EndpointKey {
    /// Host name or IP address.
    pub host: String,
    /// LAN CONTROL TCP port (normally 8023).
    pub port: u16,
    /// Eight-character network password; empty when none is configured.
    pub password: String,
}

impl EndpointKey {
    /// Build an endpoint key.
    pub fn new(host: impl Into<String>, port: u16, password: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port,
            password: password.into(),
        }
    }
}
