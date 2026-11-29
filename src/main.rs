//! Roland V-1-4K Stream Deck plugin (native, Rust).
//!
//! Built on `MikanseiLaboratory/StreamDeckPluginRust` (`streamdeck-plugin`).
//! Keys mirror the switcher's own cross-point / transition controls; the Stream
//! Deck + dials edit continuous parameters (fader, transition time, DSK, PinP /
//! SPLIT / ROI positions, audio levels, camera speed) and the touch strip
//! changes what the dial edits.

mod action_impls;
mod actions;
mod dial;
mod pool;
mod render;
mod runtime;
mod settings;

use streamdeck_plugin::Plugin;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Actions are registered through `inventory`; reference them so the linker
    // keeps the registrations in a binary build.
    action_impls::force_link();

    let state = runtime::AppState::new();
    Plugin::builder(std::env::args().skip(1))
        .state(state)
        .add_registered_actions()
        .run()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    /// Every action UUID in the manifest must be registered by
    /// `#[streamdeck_action]`; a missing registration makes Stream Deck load a
    /// blank action.
    #[test]
    fn every_manifest_action_is_registered() {
        crate::action_impls::force_link();
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/plugin/com.flowingspdg.roland.v14k.sdPlugin/manifest.json"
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
