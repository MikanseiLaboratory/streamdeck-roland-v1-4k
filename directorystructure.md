# ディレクトリ構成

```
crates/v14k-pool/         V-1-4K の LAN 接続、ログイン、ポーリング、再接続
crates/v14k-plugin/       Stream Deck プラグイン本体とアクション
  src/kind.rs             アクション UUID と種別
  src/contracts.rs        設定と Property Inspector の型（ts-rs）
  src/ops.rs              キー操作 → コマンド変換
  src/dial.rs             ダイヤル操作（回転・押下・タッチ・表示）
  src/render.rs           キー画像（タリー・オンエア表示）
  src/state.rs            接続プールのイベントから UI を更新する共有状態
  src/actions.rs          `#[streamdeck_action]` による 31 アクションの登録
pi/                       Property Inspector (React + Vite)
plugin/dev.mikanseilaboratory.v14k.sdPlugin/
  manifest.json
  en.json
  images/
  propertyinspector/      Vite のビルド出力
  bin/plugin              macOS ユニバーサルバイナリ
  bin/plugin.exe          Windows 実行ファイル
publish.sh / publish.ps1
```

設定型は `crates/v14k-plugin/src/contracts.rs` が唯一の定義で、
`cargo run -p v14k-plugin --bin typegen` が `pi/src/generated/contracts.ts` を生成します。
