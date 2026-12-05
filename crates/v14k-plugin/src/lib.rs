//! Roland V-1-4K Stream Deck plugin library.

pub mod actions;
pub mod contracts;
pub mod dial;
pub mod kind;
pub mod ops;
pub mod render;
pub mod state;

/// Ensure the action registrations are linked into the binary.
pub fn force_link() {
    actions::force_link();
}

#[cfg(test)]
mod tests {
    /// Every action UUID in the manifest must be registered by
    /// `#[streamdeck_action]`, with a matching controller kind.
    #[test]
    fn every_manifest_action_is_registered() {
        crate::force_link();
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../plugin/dev.mikanseilaboratory.v14k.sdPlugin/manifest.json"
        );
        let text = std::fs::read_to_string(path).expect("manifest.json");
        let manifest: serde_json::Value = serde_json::from_str(&text).expect("manifest json");
        let actions = manifest["Actions"].as_array().expect("Actions array");
        assert_eq!(actions.len(), 31, "expected 22 keypad + 9 encoder actions");

        let mut registry = streamdeck_plugin::Registry::new();
        registry.add_registered();
        for action in actions {
            let uuid = action["UUID"].as_str().expect("action UUID");
            let registration = registry
                .get(uuid)
                .unwrap_or_else(|| panic!("action {uuid} is in the manifest but not registered"));
            let expected = action["Controllers"]
                .as_array()
                .and_then(|controllers| controllers.first())
                .and_then(|value| value.as_str())
                .unwrap_or("Keypad");
            assert_eq!(
                format!("{:?}", registration.controller),
                expected,
                "controller mismatch for {uuid}"
            );
        }
    }
}
