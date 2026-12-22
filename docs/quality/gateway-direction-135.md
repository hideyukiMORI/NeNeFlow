# #135　外部ゲートウェイの方向と明示既定値

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/135)・[ADR 0062](../adr/0062-gateway-direction.md)

ED-021、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と実装

- #134 で ReadOnly(Attribute) だった [overlays の QR 例](https://github.com/bpmn-io/bpmn-js-examples/blob/19d154a0b76d895dc1519799d1a6809349ed6f8a/overlays/resources/qr-code.bpmn)（SHA-256 9568D8FC5C78CE8AE05EB6E8AAFB307D55CCA55B9CAAB1C80629DBDC2EE830DA）を調査。[BPMN §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=319)、Semantic.xsd と BPMN20.xsd の標準値に限定した。開始時 CPU 10%。
- 排他と並列の明示方向を接続から照合。追加入力で Mixed、削除・付替えで複数の入出力がなくなった場合に Unspecified へ更新。方向指定のない図と明示 Unspecified は変更しない。標準の型言語とタスクの数量1・補償対象外は省略と明示を区別。実行や補償の実装は対象外。スキーマ・依存変更なし。

## 実施結果

- 低優先度、オフライン、1並列。`cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py`、`cargo build --locked -p flow_app --bin flow_app` 成功。
- `cargo test --locked -p flow_storage -p flow_edit --lib -- gateway_direction reconnect_preserves parallel_gateway_retains removing_a_gateway parallel_external_protection document_attributes_survive model_order_preserves v1_fixture` は初回9件成功、1件が従来の正常な Diverging も拒否する前提で失敗。この入力で Native 不可・Import 可・別名保存で方向保持を確認し、不整合・未知の方向と並列 default の保護も試験。該当再試験は成功、Clippy 複雑度12/10、分割後11/10 を検出。取込と保護に整理して `cargo test --locked -p flow_storage --lib -- parallel_external` 2件、flow_storage の Clippy と規約検査（負例32）成功。
- D の qr では試験が参加者を11と想定し失敗。原本の参照先を確認して参加者12・開始11に訂正。qr2 の外部出力は厳密なモデル一致に失敗。bpmn-moddle 10 が XML Schema と XPath の言語、数量と補償の既定値を省略し、11.0/12.0 を 11/12 にしたため。Flow 自身の別名保存・再読込はモデル完全一致。製品の照合は緩めず、試験の比較用にこの差だけを明記した期待値を用意。
- qr3（35 ID）と directions（32 ID、[自作の出荷図](../../crates/flow_storage/fixtures/directed-shipping.bpmn)）の rs / mjs で DocumentFile Import → Native → 外部 → Import。両方とも外部の上記差だけを反映した比較用モデルと一致。再解析警告なし、原本不変、原本・Flow・外部再出力の計6件で XSD 成功。Windows での新たな手操作は未実施。
- GitHub 検索から modeling-api/resources/diagram.bpmn と bpmn-properties・custom-modeling-rules の test/spec/diagram.bpmn の内容を追加調査。後者2件はベンダー名前空間あり。受入試験件数に含めない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/135-direction に保持し、統合・必要反映後に整理する。
