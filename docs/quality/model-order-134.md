# #134　工程と順序フローの混在した宣言順

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/134)・[ADR 0061](../adr/0061-model-order.md)

ED-020、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と実装

- #133 の Web 照会で見つからなかった別例を GitHub コード検索で調査。開始時 CPU 20%。D の baseline.rs で変更前の DocumentFile を呼び、[modeling-api の編集例](https://github.com/bpmn-io/bpmn-js-examples/blob/19d154a0b76d895dc1519799d1a6809349ed6f8a/modeling-api/resources/editingElements.bpmn)（SHA-256 B830E1BDADFB7DC53178E545CAD1612FC040041A1AFE811E48841CB9F4A3567F）と [overlays の QR 例](https://github.com/bpmn-io/bpmn-js-examples/blob/19d154a0b76d895dc1519799d1a6809349ed6f8a/overlays/resources/qr-code.bpmn) の両方で ReadOnly(Attribute) を確認。公開例の原文は収載しない。
- Camunda Modeler の出力を示す前者には BPMN20.xsd の固定の相対指定と工程・経路の交互宣言がある。固定指定を解決せず保持。ModelItem で親ごとに宣言順を再構成し、追加・削除に追従。従来の別々のノードと線の出力を一本化。DI 表示順と明示した送出順から分離。複数階層の任意の入れ子は対象外。依存・スキーマ変更なし。

## 検証

- 低優先度、オフライン、1並列。`cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py`、`cargo build --locked -p flow_app --bin flow_app` 成功。試験追加後の flow_storage の fmt、Clippy、規約検査（負例32）も成功。
- `cargo test --locked -p flow_storage --lib -- model_order plane_order participant_ subprocess_ message_round purchase_round document_order v1_fixture unsupported_external_details` 18件成功。前方参照の親子、改名1か所以外の全文一致、削除と子経路の追加、順序の独立性、未知パス・未知属性・範囲外参照の保護、旧図バイト一致。
- D の camunda と nested の rs / mjs。上記編集例と自作 [mixed-model](../../crates/flow_storage/fixtures/mixed-model.bpmn) を DocumentFile で Import → 別名で Native → bpmn-moddle 10 で再保存 → Import。再読込モデル一致、警告なし、原本不変、XSD 6件成功。前者は32 ID、14要素の宣言順、先頭と末尾の DI、排他送出順と出力元を確認。後者は27 ID、親5件と子7件の順を照合。Camunda Modeler 本体での操作は未確認。
- QR 例には gatewayDirection、タスク既定値、typeLanguage の明示があり、Semantic.xsd と BPMN20.xsd を調査。次の課題に分離。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/134-model-order に保持し、統合・必要反映後に整理する。
