//! Connection state shown on keys, dials and in the property inspector.

/// State of one endpoint connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// TCP connect or login in progress.
    Connecting,
    /// Logged in; polling.
    Connected,
    /// Waiting before the next reconnect attempt.
    Retrying {
        /// Seconds until the next attempt.
        backoff_secs: u64,
        /// Last transport error.
        error: String,
    },
    /// Login was rejected; the pool does not retry automatically.
    AuthFailed(String),
    /// The idle timer closed the connection.
    Disconnected,
}

impl ConnectionStatus {
    /// Short label for the property inspector.
    pub fn label(&self) -> String {
        match self {
            Self::Connecting => "Connecting…".to_string(),
            Self::Connected => "Connected".to_string(),
            Self::Retrying {
                backoff_secs,
                error,
            } => format!("Retrying in {backoff_secs}s ({error})"),
            Self::AuthFailed(reason) => format!("Authentication failed ({reason})"),
            Self::Disconnected => "Disconnected".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels() {
        assert_eq!(ConnectionStatus::Connected.label(), "Connected");
        assert!(ConnectionStatus::Retrying {
            backoff_secs: 4,
            error: "reset".to_string()
        }
        .label()
        .contains("4s"));
        assert!(
            ConnectionStatus::AuthFailed("Password rejected".to_string())
                .label()
                .contains("Authentication failed")
        );
    }
}
