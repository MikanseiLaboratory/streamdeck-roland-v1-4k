//! Stream Deck settings and property-inspector contracts.

use serde::{Deserialize, Serialize};
use streamdeck_plugin::{export_ts, TS};
use v14k_pool::EndpointKey;

fn default_port() -> u16 {
    8023
}

fn default_source() -> String {
    "INPUT1".into()
}

/// Per-action settings persisted by Stream Deck.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename_all = "camelCase")]
#[serde(default, rename_all = "camelCase")]
pub struct ActionSettings {
    /// Host name or IP address of the switcher.
    pub host: String,
    /// LAN CONTROL TCP port.
    pub port: u16,
    /// Eight-character network password; empty when none is configured.
    pub password: String,
    /// off / pgm / pst / both
    pub tally_check: String,
    /// Action-specific operation selector.
    pub op: String,
    /// Source token (`HDMI1`, `INPUT3`, …).
    pub source: String,
    /// ON / OFF for `*_set` operations.
    pub state: bool,
    /// Transition target (`MIX`, `WIPE`, `DSK1`, `OUTPUTFADE`).
    pub target: String,
    /// Transition time in 0.1 s units.
    pub time: String,
    /// Numeric value (level, gain, delay).
    pub level: String,
    /// DSK gain, 0–255.
    pub gain: String,
    /// Audio input token.
    pub input: String,
    /// Assignment token.
    pub assign: String,
    /// Video output port (`HDMI3` / `HDMI4`) or audio output connector.
    pub output: String,
    /// Audio output bus.
    pub bus: String,
    /// ROI index (`ROI1`–`ROI4`).
    pub roi: String,
    /// Camera index (`CAMERA1`–`CAMERA5`).
    pub camera: String,
    /// Camera preset number 1–100.
    pub preset: String,
    /// Pan direction.
    pub pan: String,
    /// Tilt direction.
    pub tilt: String,
    /// Zoom direction.
    pub zoom: String,
    /// Focus direction.
    pub focus: String,
    /// Camera pan/tilt speed 1–24.
    pub speed: String,
    /// Test pattern.
    pub pattern: String,
    /// Test tone.
    pub tone: String,
    /// Auto-switching scan order.
    pub scan: String,
    /// Scene memory slot 1–8.
    pub slot: String,
    /// Still-capture source.
    pub still_source: String,
    /// Still capture/delete target.
    pub still_target: String,
    /// Raw command without the trailing `;`.
    pub custom: String,
    /// Audio delay in 0.1 ms units.
    pub delay: String,
}

fn default_mix() -> String {
    "MIX".into()
}

fn default_time() -> String {
    "10".into()
}

fn default_audio_input() -> String {
    "XLR1".into()
}

fn default_output() -> String {
    "HDMI3".into()
}

fn default_bus() -> String {
    "MAIN".into()
}

fn default_roi() -> String {
    "ROI1".into()
}

fn default_camera() -> String {
    "CAMERA1".into()
}

fn default_preset() -> String {
    "1".into()
}

fn default_stop() -> String {
    "STOP".into()
}

fn default_speed() -> String {
    "12".into()
}

fn default_off() -> String {
    "OFF".into()
}

fn default_scan() -> String {
    "NORMAL".into()
}

fn default_still() -> String {
    "STILL1".into()
}

impl Default for ActionSettings {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: default_port(),
            password: String::new(),
            tally_check: String::new(),
            op: String::new(),
            source: default_source(),
            state: true,
            target: default_mix(),
            time: default_time(),
            level: String::new(),
            gain: String::new(),
            input: default_audio_input(),
            assign: String::new(),
            output: default_output(),
            bus: default_bus(),
            roi: default_roi(),
            camera: default_camera(),
            preset: default_preset(),
            pan: default_stop(),
            tilt: default_stop(),
            zoom: default_stop(),
            focus: default_stop(),
            speed: default_speed(),
            pattern: default_off(),
            tone: default_off(),
            scan: default_scan(),
            slot: default_preset(),
            still_source: default_source(),
            still_target: default_still(),
            custom: String::new(),
            delay: String::new(),
        }
    }
}

impl ActionSettings {
    /// Endpoint identity, or `None` when no host is configured.
    #[must_use]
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

/// One row in the property inspector's endpoint list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct EndpointInfo {
    /// Host name or IP address.
    pub host: String,
    /// TCP port.
    pub port: u16,
    /// Connection status label.
    pub status: String,
}

/// Message to the property inspector.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PiOut {
    /// Connection status label.
    pub status: String,
    /// Product name reported by `VER`.
    pub model: Option<String>,
    /// Firmware version reported by `VER`.
    pub version: Option<String>,
    /// Known endpoints.
    pub endpoints: Vec<EndpointInfo>,
}

impl PiOut {
    /// Build a status-only message.
    #[must_use]
    pub fn status(status: impl Into<String>) -> Self {
        Self {
            status: status.into(),
            model: None,
            version: None,
            endpoints: Vec::new(),
        }
    }

    /// Attach known endpoints.
    #[must_use]
    pub fn with_endpoints(mut self, endpoints: Vec<EndpointInfo>) -> Self {
        self.endpoints = endpoints;
        self
    }

    /// Attach the device model and firmware version.
    #[must_use]
    pub fn with_device(mut self, model: Option<String>, version: Option<String>) -> Self {
        self.model = model;
        self.version = version;
        self
    }
}

/// Message from the property inspector.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PiMessage {
    /// `propertyInspectorConnected` or `test_connection`.
    #[serde(default)]
    pub property_inspector: Option<String>,
    /// Command name.
    #[serde(default)]
    pub command: Option<String>,
    /// Host supplied with a test request.
    #[serde(default)]
    pub host: Option<String>,
    /// Port supplied with a test request.
    #[serde(default)]
    pub port: Option<u16>,
    /// Password supplied with a test request.
    #[serde(default)]
    pub password: Option<String>,
}

export_ts!(ActionSettings);
export_ts!(EndpointInfo);
export_ts!(PiOut);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_usable() {
        let settings: ActionSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.port, 8023);
        assert!(settings.state);
        assert_eq!(settings.source, "INPUT1");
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
    fn settings_round_trip_uses_camel_case() {
        let settings = ActionSettings {
            tally_check: "pgm".into(),
            still_source: "HDMI3".into(),
            ..ActionSettings::default()
        };
        let value = serde_json::to_value(&settings).unwrap();
        assert_eq!(value["tallyCheck"], "pgm");
        assert_eq!(value["stillSource"], "HDMI3");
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
}
