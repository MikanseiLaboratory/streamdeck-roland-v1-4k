//! Roland V-1-4K Stream Deck plugin (native, Rust).
//!
//! Built on `MikanseiLaboratory/StreamDeckPluginRust` (`streamdeck-plugin`).
//! Keys mirror the switcher's own cross-point / transition controls; the Stream
//! Deck + dials edit continuous parameters (fader, transition time, DSK, PinP /
//! SPLIT / ROI positions, audio levels, camera speed) and the touch strip
//! changes what the dial edits.

use streamdeck_plugin::Plugin;
use v14k_plugin::force_link;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    force_link();
    let state = v14k_plugin::state::AppState::new();
    Plugin::builder(std::env::args().skip(1))
        .state(state)
        .add_registered_actions()
        .run()
        .await?;
    Ok(())
}
