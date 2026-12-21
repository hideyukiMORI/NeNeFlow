# #130　図形と経路が混在する平面の記載順を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/130)・[ADR 0057](../adr/0057-plane-order.md)

ED-016、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応と試行

- hide の指示で Flow の1時間ごとの自動実行を停止。再照会で paused。#129 e7b8417 の上で直接作業。CPU 6% で開始。未完了課題を確認し GitHub CLI で登録。[bpmn-js 公開例](https://github.com/bpmn-io/bpmn-js-examples/blob/main/starter/diagram.bpmn) の構造を再確認し、混在順と排他のマーカー指定を切り分けた。他にラベル書式・タスクのラベル、内部参加者、名称のないレーン、既定属性などがある。
- flow_domain の PlaneItem、Process と編集時の整合処理、FlowNode の明示マーカー、flow_storage の XML 境界、DI 出力に反映。補助 ID は従来どおり再生成。複数平面に拡大せず、既存照合を維持。スキーマ・依存変更なし。画面の重なりは従来通りで、今回は XML の順序を保持。
- 低優先度・オフライン・1 ジョブ。cargo fmt -p flow_domain -p flow_storage;cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings;python -B eng/conformance.py、cargo test --locked -p flow_storage --lib -- plane_order document_order v1_fixture message_round_trip label_bounds_import subprocess_nested purchase_round_trips lane_membership explicit_links_keep unsupported_external_details の12件、cargo build --locked -p flow_app --bin flow_app 成功。連動削除・新しいタスクと経路の追加、既定経路、非表示指定・誤参照・重複 ID 保護、旧形式を確認。
- [混在順の購買図](../../crates/flow_storage/fixtures/mixed-plane.bpmn)を DocumentFile::open で読み、create で別名保存・再開し Native とモデル一致を確認。D 専用の [#128 の外部検査](document-attributes-128.md) と同じ bpmn-moddle を使い、planeElement が submit / regular / enter / limit / normal / route / approve の順、排他マーカー表示、既定 regular、入出力警告0件を確認。外部の再出力は Import になり Process が全項目一致。原本 SHA-256 不変。入力・保存後・外部再出力の3点で BPMN20.xsd 検査成功。試験スクリプトは D 側の trial.rs と trial.mjs。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/130-order に保持し、統合・必要反映後に整理する。
