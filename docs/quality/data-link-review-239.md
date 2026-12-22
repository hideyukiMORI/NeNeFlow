# #239　データ関連の両端と経路の比較

2026-12-22 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/239)・[ADR 0164](../adr/0164-data-link-review.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-082 / 112、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_storage で検証済みの工程内項目の ID を flow_domain の DataLink に残す。flow_review は解決済みの関連を ID で照合し、同じ方向での受渡先と配置の変更を区別。片側だけ、方向違い、重複 ID を検査。工程内項目の指定なしと関連自体の未解決を分ける。座標の列挙は順序線と共通。アプリの拒否メッセージと比較番号の表示を更新。
- 最初のパス調査で PowerShell のワイルドカードを rg が開けず、ディレクトリと対象ファイルで再確認。アプリの cargo check、保存15件・表示2件、Clippy、規約検査（負例32件）、ビルド成功。flow_review はこのフィルターで単体試験0件、保存試験から実際の比較を検査。
- D:/NeNeFlow/outputs/239-data-link-review/ の verify.rs で [bpmn-js の copy-properties](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) と [MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) のコピーを使用。前者の入出力4本、後者の入力1本を保持。両方で同一0件、経路の座標変更は配置1件、受渡先変更は業務1件、両方を変更したときは各1件。配置を除くと順に0、0、1、1件。レポート、入力不変、読取専用、編集再開・保存拒否を確認。変換の内容、関連の作図・保存、全体検査・統合・申請は未対応。

```powershell
cargo check --locked -p flow_app
cargo test --locked -p flow_storage -p flow_review -p flow_view --lib --no-fail-fast -- data_links_ data_review_ definition_review_ layout_filter_ coordinates route_summary execution_flag
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
```
