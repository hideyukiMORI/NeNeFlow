# #139　Camunda Modeler の実行先属性

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/139)・[ADR 0066](../adr/0066-modeler-attributes.md)

ED-025、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査・実装

- GitHub の bpmn-js に含まれる [Camunda Modeler の横レーン例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.only.bpmn) などを確認。BPMN20.xsd の definitions は別名前空間の属性を許す。開始時 CPU 7%。
- executionPlatform と executionPlatformVersion を名前空間 URI とローカル名の組で取得し、別名保存で modeler 接頭辞に正規化する。値の個別省略、空文字、特殊文字に対応。実行先へ接続せず、実行可能文書・未知の属性・要素や再現できない名前空間の参照を保護する。スキーマ・依存変更なし。

## 試験

- 低優先度、オフライン、各1並列。`cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py`、`cargo build --locked -p flow_app --bin flow_app`、`cargo test --locked -p flow_storage --lib -- modeler_platform document_attributes qualified_ unsupported_external_details external_inspection optional_label_no v1_fixture` 14件成功。試験追加後の flow_storage fmt、Clippy、規約検査（負例32）成功。
- D の modeler.rs / mjs で [自作の非実行の受付図](../../crates/flow_storage/fixtures/modeler-office.bpmn)（14 ID、3図形）を DocumentFile で Import → 別名保存 Native → bpmn-moddle 10 → Import。原本不変、警告なし、モデル一致。両属性と非実行を確認。
- D の lanes.rs / mjs で上記公開例の実行可能な原本（SHA-256 5F9B74B2D7B0C0246CE3DD6EE269AE3091ECF69D1739A8D2C8A1529C519F7F7C）は ReadOnly(Attribute)、ハッシュ不変。別の試験用コピーだけ isExecutable を false にして同じ往復を確認。9 ID、レーン2件の名前・順番、空ラベル2件、実行先情報の維持、警告なし、モデル一致。XSD は自作図3件・公開原本1件・非実行の派生図3件、計7件成功。実行可能文書そのものの編集と Camunda Modeler 本体の操作は対象外。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/139-modeler に保持し、統合・必要反映後に整理する。
