# #132　外部の単一参加者と無名レーン

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/132)・[ADR 0059](../adr/0059-starter-collaboration.md)

ED-018、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と実装

- [bpmn-js starter](https://github.com/bpmn-io/bpmn-js-examples/blob/main/starter/diagram.bpmn) の手元の原本 SHA-256 は 985C2C317AF60A00B83D62FD218B63E2949B293D612B32C50937CD1304F1ABA2。#128 の閲覧専用サンプルを #129〜131 と合わせて確認。配布用には独立した [受付の図](../../crates/flow_storage/fixtures/office.bpmn) を作成した。着手時 CPU 10%。検索時の Windows ワイルドカードと gateway.rs の階層誤りはパスを修正。
- 参加者、協業、レーン集合の ID と名前、矩形、書式とプロセスとの前後関係を保持。作図の採番とレーン編集で文書 ID を共通に予約。無名レーンの移動と最終レーン削除にも対応。明示された既定値と標準スキーマのヒントを保持し、空の対象名前空間は別名保存で正規化する。読み込み時の外部取得なし。スキーマ・依存変更なし。
- 複数内部プロセス、任意の拡張、未知版の保存は不可。参加者の取込位置は固定。枠を超える編集への自動拡張、書式や回転の描画再現、参加者自体の編集は対象外。

## 検査

- 低優先度、オフライン、ビルド・試験各1並列。`cargo test --locked -p flow_storage -p flow_edit --lib -- participant message_round_trip lane_membership label_style_reserves document_attributes_reserve unsupported_external_details v1_fixture` 9件成功。誤った参照、未知スキーマ、拡張、レーンの宣言不一致など10変種の保存保護、旧版、#126 の生成枠を検証。追加の `cargo test --locked -p flow_storage --lib -- participant_supports` 1件成功。参加者がプロセスより前にある図へ外部プールを追加し、メッセージと順序フローを混在させ再読込一致。
- `cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py` 成功。試験・表示追加後に変更クレートの Clippy と規約検査（負例32）も成功。入出力変更後の `cargo build --locked -p flow_app --bin flow_app` 成功。
- D の starter1 と office の rs / mjs で DocumentFile の Import → 別名保存 → Native → bpmn-moddle 10 → Import。両方とも警告なし、モデル一致、原本ハッシュ不変、原本・Flow・外部の計6ファイルが5 XSD に適合。公開例で35 ID、図形・経路14、参加者と内部プロセス参照、レーン所属6件、Arial、改行、No → Yes の明示順を確認。
- Windows DPI 120、独立した非表示の試験 PID。UI Automation 補助の文字列置換で末尾が重複し初回終了1。組み立てを修正し、starter1 を外部図として開き、最初の工程を Scan QR code から「QRを読み取る」に改名し「外部図の編集.bpmn」へ保存。原本ハッシュ不変、Flow 出力と名称以外全文一致、XSD 成功、正常終了。
- 1280×720 と 680×420 の実描画（before）で参加者名の欠落、タスクの見切れを確認。Claude を非表示で /design（Canvas 共有）指定し相談したが週間上限で回答なし。参加者を枠の上に表示し、再描画（names）で両サイズを確認。印刷投影に同じ名前を追加。`cargo test --locked -p flow_view --lib -- participant_prints` 1件成功、特殊文字のエスケープと重複なし。実印刷と読み上げは未確認。見切れとイベント文字の重なりは #133。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/132-starter に保持し、統合・必要反映後に整理する。
