//! Action settings persisted by Stream Deck, plus property-inspector messages.
//!
//! The settings struct is only a serde view of `payload.settings` on each
//! event; do not cache it in a map keyed by context.

use serde::{Deserialize, Serialize};

fn default_port() -> u16 {
    8023
}

/// Connection identity shared by every action that talks to the same switcher.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EndpointKey {
    pub host: String,
    pub port: u16,
    pub password: String,
}

/// Per-action settings.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ActionSettings {
    pub host: String,
    pub port: u16,
    pub password: String,
    /// `manual` (enter host/password) or `saved` (pick an existing endpoint).
    pub connection_mode: String,
    /// off / pgm / pst / both
    pub tally_check: String,
    /// Action-specific operation selector.
    pub op: String,
    /// Source token (`HDMI1`, `INPUT3`, …).
    pub source: String,
    /// ON (true) / OFF (false) for `*_set` operations.
    pub state: bool,
    /// Transition target (`MIX`, `WIPE`, `DSK1`, `OUTPUTFADE`).
    pub target: String,
    /// Transition time in 0.1 s units.
    pub time: String,
    /// Numeric value (level, gain, delay).
    pub level: String,
    pub gain: String,
    /// Audio input token.
    pub input: String,
    /// Output/input assignment token.
    pub assign: String,
    /// Video output port (`HDMI3` / `HDMI4`).
    pub output: String,
    /// Audio output bus.
    pub bus: String,
    /// Encoder axis / sub-parameter (`h` / `v` / `level` / `gain` / …).
    pub axis: String,
    /// ROI index (`ROI1`–`ROI4`).
    pub roi: String,
    /// Camera index (`CAMERA1`–`CAMERA5`).
    pub camera: String,
    /// Camera preset number 1–100.
    pub preset: String,
    pub pan: String,
    pub tilt: String,
    pub zoom: String,
    pub focus: String,
    pub speed: String,
    pub pattern: String,
    pub tone: String,
    pub scan: String,
    /// Scene memory slot 1–8.
    pub slot: String,
    pub still_source: String,
    pub still_target: String,
    /// Raw command without the trailing `;`.
    pub custom: String,
    /// Audio delay in 0.1 ms units.
    pub delay: String,
}

impl Default for ActionSettings {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: default_port(),
            password: String::new(),
            connection_mode: "manual".to_string(),
            tally_check: String::new(),
            op: String::new(),
            source: "INPUT1".to_string(),
            state: true,
            target: "MIX".to_string(),
            time: "10".to_string(),
            level: String::new(),
            gain: String::new(),
            input: "XLR1".to_string(),
            assign: "PGM".to_string(),
            output: "HDMI3".to_string(),
            bus: "MAIN".to_string(),
            axis: String::new(),
            roi: "ROI1".to_string(),
            camera: "CAMERA1".to_string(),
            preset: "1".to_string(),
            pan: "STOP".to_string(),
            tilt: "STOP".to_string(),
            zoom: "STOP".to_string(),
            focus: "STOP".to_string(),
            speed: "12".to_string(),
            pattern: "OFF".to_string(),
            tone: "OFF".to_string(),
            scan: "NORMAL".to_string(),
            slot: "1".to_string(),
            still_source: "HDMI1".to_string(),
            still_target: "STILL1".to_string(),
            custom: String::new(),
            delay: "0".to_string(),
        }
    }
}

impl ActionSettings {
    /// Endpoint identity, or `None` when no host is configured.
    pub fn endpoint(&self) -> Option<EndpointKey> {
        let host = self.host.trim();
        if host.is_empty() {
            return None;
        }
        Some(EndpointKey {
            host: host.to_string(),
            port: if self.port == 0 {
                default_port()
            } else {
                self.port
            },
            password: self.password.clone(),
        })
    }
}

/// Message from the property inspector.
#[derive(Debug, Default, Deserialize)]
pub struct PiMessage {
    #[serde(default)]
    pub property_inspector: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub password: Option<String>,
}

/// Message to the property inspector.
#[derive(Debug, Clone, Serialize)]
pub struct PiOut {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<EndpointInfo>,
}

/// One row in the property inspector's endpoint list.
#[derive(Debug, Clone, Serialize)]
pub struct EndpointInfo {
    pub host: String,
    pub port: u16,
    pub status: String,
}

impl PiOut {
    pub fn status(status: impl Into<String>) -> Self {
        Self {
            status: status.into(),
            model: None,
            version: None,
            endpoints: Vec::new(),
        }
    }

    pub fn with_endpoints(mut self, endpoints: Vec<EndpointInfo>) -> Self {
        self.endpoints = endpoints;
        self
    }

    pub fn with_device(mut self, model: Option<String>, version: Option<String>) -> Self {
        self.model = model;
        self.version = version;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_usable() {
        let settings: ActionSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.port, 8023);
        assert_eq!(settings.password, "");
        assert!(settings.endpoint().is_none());
    }

    #[test]
    fn endpoint_trims_host() {
        let settings: ActionSettings =
            serde_json::from_str(r#"{"host":" 192.168.0.10 ","port":8023,"password":"12345678"}"#)
                .unwrap();
        let endpoint = settings.endpoint().unwrap();
        assert_eq!(endpoint.host, "192.168.0.10");
        assert_eq!(endpoint.port, 8023);
    }

    #[test]
    fn port_zero_falls_back_to_default() {
        let settings: ActionSettings =
            serde_json::from_str(r#"{"host":"10.0.0.2","port":0}"#).unwrap();
        assert_eq!(settings.endpoint().unwrap().port, 8023);
    }

    #[test]
    fn pi_message_reads_test_connection() {
        let message: PiMessage = serde_json::from_str(
            r#"{"command":"test_connection","host":"192.168.0.10","password":"1234"}"#,
        )
        .unwrap();
        assert_eq!(message.command.as_deref(), Some("test_connection"));
        assert_eq!(message.host.as_deref(), Some("192.168.0.10"));
    }

    #[test]
    fn pi_out_omits_empty_fields() {
        let json = serde_json::to_value(PiOut::status("Connected")).unwrap();
        assert_eq!(json["status"], "Connected");
        assert!(json.get("endpoints").is_none());
        assert!(json.get("model").is_none());
    }
}
