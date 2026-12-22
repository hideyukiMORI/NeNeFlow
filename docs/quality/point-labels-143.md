# #143　幅と高さがゼロのラベル位置

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/143)・[ADR 0070](../adr/0070-point-labels.md)

ED-029、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 事例と境界

- [BpmnUpdater.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/BpmnUpdater.bpmn) の公開原図を D に保管。#142 の実ライブラリを使う probe.rs で InvalidBounds（50行11列）を再現。XSD 成功。変更後は ReadOnly(EditRules)。名前属性のないタスク2件があるため、そのままの編集はこの段階では未対応。
- flow_domain の LabelPosition は面積のある Bounds と点 Waypoint のどちらか。ラベル省略・位置なしとも区別。FlowNode と SequenceFlow の表示用矩形には点を渡さず、既存の自動配置を使う。flow_storage の XML 境界で位置を判定し、出力で点を 0×0 に戻す。図形本体と片辺だけゼロの制約は維持。点だけの位置変更の比較表示は対象外。スキーマ変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 成功、規約負例32件成功。cargo test --locked -p flow_storage -p flow_view -p flow_review --lib -- label_ point_label uneven_lane_shift v1_fixture で保存12件・表示印刷3件・比較1件成功。負サイズ、片辺だけゼロ、NaN、図形本体のゼロ、重複、移動と再読込、v1 保存も確認。
- cargo build --locked -p flow_app --bin flow_app 成功。D の試験用コピーにのみ名前2件を追加。points.rs・points.mjs で Import → 別名保存 → Native → bpmn-moddle 10 読込・再保存・再読込（警告なし、32 ID・平面14要素、0×0 のラベル9件）→ Import とモデル一致。入力ハッシュ不変。XSD は加工前と試験用3段階が成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/143-points に保持し、統合・必要反映後に整理する。
