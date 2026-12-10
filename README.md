# Roland V-1-4K Plugin for StreamDeck

Stream Deck plugin for the Roland V-1-4K video switcher.

Download the latest plugin from the [releases page](https://github.com/MikanseiLaboratory/streamdeck-roland-v1-4k/releases/latest).

## Requirements

- Stream Deck 6.4+ (Stream Deck + for the dial actions)
- V-1-4K with LAN CONTROL enabled (TCP 8023) and an 8-character network password
- Windows 10 or macOS 10.15+

## Use

1. On the V-1-4K, open **MENU → NETWORK → LAN SETUP** and check the IP address and **NETWORK PASSWORD** (8 characters).
2. Add a key or dial, enter the host, port (8023) and password, then press **Test connection**.
3. Actions sharing the same host, port and password share one TCP connection.

Keys mirror the switcher's own controls (PGM/PST cross-points with tally lights, CUT, AUTO, output fade,
DSK, PinP, SPLIT, ROI, assignments, audio, memory, stills, PTZ cameras). The Stream Deck + dials edit
continuous values: video fader, transition time, DSK level/gain, PinP/SPLIT/ROI positions, audio levels
and camera speed. Touch taps change what the dial edits.

If a key stays on **Retrying** or shows **Authentication failed**, the reason is on the property
inspector status line. The same messages are written to the plugin log:

- Windows: `%APPDATA%\Elgato\StreamDeck\logs\dev.mikanseilaboratory.v14k.log`
- macOS: `~/Library/Logs/ElgatoStreamDeck/dev.mikanseilaboratory.v14k.log`

## Build

`roland-rs` and `streamdeck-plugin` are pulled from GitHub at the revisions pinned in `Cargo.toml`.

```sh
cargo test --workspace
cargo run -p v14k-plugin --bin typegen
cd pi && npm install && npm run build
```

`INSTALL=1 ./publish.sh` installs the local build (macOS). On Windows, `./publish.ps1 -Install`.

## License

[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).

## Requirements

- Stream Deck 7.1 or later
- Windows 10 or 11 (64-bit), macOS 13 Ventura or later
- Roland V-1-4K reachable over the network

## Icons and Marketplace assets

```sh
cd tools/marketplace && npm install
npm run icons     # plugin, category and per-action icons, key faces
npm run listing   # marketplace/ app icon, thumbnail and gallery
npm run check     # manifest and asset rules
```
