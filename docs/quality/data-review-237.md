# #237　データの名称・参照先と配置を比較

2026-12-22 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/237)・[ADR 0162](../adr/0162-data-review.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-109 / 110、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_review の共通 ID 照合と配置フィルターを使用。定義と図上の参照を分け、参照先だけが変わった場合も旧版・新版の ID を示す。対応したデータ要素の件数を flow_domain の比較対象外の集計から除き、注釈と関連の診断は従来どおり。flow_app で重複 ID に対処。flow_view は図にない項目を別の工程に割り当てない。
- cargo check 成功。保存試験18件成功、1件失敗。ラベル位置の試料で x=546 の経路の折れ点も移動していたため dc:Bounds に限定して修正。単独のラベル移動と表示番号の試験成功。Clippy で describe が67行になったため同じ ID・種類を根拠として記載する処理を定義と共用。比較10件、Clippy、規約検査（負例32件）とアプリビルド成功。
- D:/NeNeFlow/outputs/237-data-review/ で revise.mjs により同名のストア2個、同名の定義2個を含む外部 BPMN 3組を bpmn-moddle で作成。verify.rs で取込・保存・再読込、台帳の現行版と下書きの再読込・比較を確認。ストア切替と図形移動は業務1件と配置1件、オブジェクト切替は業務1件、ラベル移動は配置1件。配置を除いた件数は順に1、1、0。XSD 9件成功。データ関連やコレクション、全体検査・統合・申請は未対応。

```powershell
cargo check --locked -p flow_app
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- data_review_ data_store_ data_references_ data_links_ definition_review_ annotation_review_ comparison_badge
cargo test --locked -p flow_storage -p flow_view --lib -- data_review_defaults_names_and_labels layout_filter_renumbers_following_nodes
cargo test --locked -p flow_storage --lib -- data_review_ definition_review_ trigger_review_
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
```
