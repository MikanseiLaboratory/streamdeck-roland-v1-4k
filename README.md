# Stream Deck plugin for Roland V-1-4K

Elgato Stream Deck から Roland V-1-4K を LAN（TCP 8023）で操作するネイティブプラグイン（Rust）。
キーに加えて **Stream Deck + のダイヤル 4 基とタッチストリップ** に対応します。

このプロジェクトは Roland 非公式です。

公式ドキュメント: [V-1-4K 取扱説明書一覧](https://proav.roland.com/jp/support/by_product/v-1-4k/owners_manuals/)

## 動作

- 接続先は `ホスト / ポート(8023) / ネットワークパスワード(8桁)`。同じ組み合わせのキーは 1 本の TCP 接続を共有します。
- ログイン後、`DTH:0C0100,01;` でタリー自動送信を有効化し、`TLY;` のポーリングも併用します。
  切断時は 1 → 2 → 4 … 30 秒のバックオフで再接続し、パスワード拒否時は再試行しません（PI に理由を表示）。
- キーが画面から消えてから 30 秒間だれも使わなければ接続を閉じます。
- PGM / PST のキーはタリー（PGM=赤、PST=緑、両方=上下分割）で点灯します。PI の Tally Check で Off / PGM / PST / 両方を選べます。
- ダイヤルの値はデバイスのポーリング結果に追従し、回転中は楽観値を表示します。ROI モードはデバイスが状態を返さないため楽観更新し、次の `QROISW` で補正します。

### ダイヤルとタッチ

| ダイヤル | 回す | 押す | タッチ |
|---|---|---|---|
| Video Fader | 映像フェーダー 0–4095 | CUT | AUTO |
| Transition Time | 対象（MIX / WIPE / DSK / Output Fade）の時間 0–40 | AUTO | 対象切替 |
| DSK Level | レベル 0–255 | DSK PGM トグル | レベル ↔ ゲイン |
| PinP Position | H / V 位置（±50.0 %） | PinP PGM トグル | H / V 切替 |
| SPLIT Position | PGM / PST / 中央位置（±50.0 %） | SPLIT トグル | 編集対象切替 |
| ROI Zoom | ROI ズーム 100.0–400.0 % | ROI モードトグル | ROI1–4 切替 |
| ROI Position | H（±1920）/ V（±1080） | ROI モードトグル | H / V 切替 |
| Audio Level | 入力 / 出力レベル（−INF〜+10.0 dB） | ミュートトグル | ソロ（入力時） |
| Camera Dial | P/T 速度 1–24 | オートフォーカス ON | ズームリセット |

回転中に押しながら回すと 10 倍速で動きます。`SetTriggerDescription` で各ダイヤルの操作説明を表示します。

## インストール

1. [Releases](../../releases/latest) から `.streamDeckPlugin` をダウンロードしてダブルクリックします。
2. V-1-4K 側は `MENU → NETWORK → LAN SETUP` で IP アドレスと `NETWORK PASSWORD`（8 桁）を設定します。
3. キーを配置し、Property Inspector にホスト・ポート・パスワードを入力して **Test connection** を押します。

## 開発

```sh
cargo build --release
mkdir -p plugin/com.flowingspdg.roland.v14k.sdPlugin/bin
cp target/release/plugin plugin/com.flowingspdg.roland.v14k.sdPlugin/bin/plugin    # Windows: plugin.exe
```

`roland-rs`（`MikanseiLaboratory/roland-rs`、`bd72188`）の `tokio` feature と、`MikanseiLaboratory/StreamDeckPluginRust` の `streamdeck-plugin`（`943e9b7`、`macros` feature）に依存します。プロトコルの詳細と実機検証手順は
`roland-rs/docs/v14k-protocol-notes.md`、操作の対応表は `roland-rs/docs/v14k-operations.md` を参照してください。

テストと Lint:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```

## アクション

キー: Select PGM / Select PST / CUT / AUTO / Output Fade / Transition / PinP / DSK / SPLIT / ROI Mode /
Input Assign / Output Assign / Audio Input / Audio Output / Auto Mixing / Auto Switching / Memory /
Capture Still / Delete Still / Camera / System / Custom Command。

ダイヤル: Video Fader / Transition Time / DSK Level / PinP Position / SPLIT Position / ROI Zoom /
ROI Position / Audio Level / Camera Dial。

## 注意

- V-1-4K は同時に 1 本の制御接続を前提としています。V-1-4K RCS / V-1-4K Remote と併用する場合は
  同じホストを両方から操作しないでください。
- `Capture Still` / `Delete Still` は 100 ms の待機を挟みます（デバイス仕様）。
- 未文書化のクエリ（DSK レベル/ゲイン、HDCP、音声ミュート等）はポーリングしていません。
  状態表示が必要な項目は楽観更新または手動更新になります。

## ライセンス

MIT License. Copyright (c) 2026 Shugo Kawamura.
