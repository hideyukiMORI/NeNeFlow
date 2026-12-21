# #236　共通タスクとデータストアの定義を比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/236)・[ADR 0161](../adr/0161-definition-review.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-105 / 109、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- 前提の開発版 2b95789。D:/NeNeFlow/outputs/235-script-task/ の issue-index-2b95789.md と CSV に #123〜235 の113課題、115コミットを収録。3a3a6b7 以降の Git bundle を作り verify 成功。trial-2b95789/ に開発ビルドと24試料をハッシュ照合して配置し、trial.rs で編集開始・再読込・印刷プレビュー、5組の比較件数を確認。本課題は試用版に未収録。
- trigger_value を definition_value に変更し、flow_domain の集計と flow_review の比較で同じ射影を使用。既存の共通定義4種に globalTask、globalUserTask、dataStore を追加。表示・アプリの照合対象も改称。複数参照、未使用、宣言の並べ替え、片側だけ、異種、対象外件数を確認。
- 初回は14件成功、1件失敗。想定3件に対して未対応のモデル要素が5件。store-refs にはデータ要素3件に加え、ADR 0128 により入力診断を残す注釈と関連が1件ずつある。既存 data-shipping の5件・図形4件と照合して試験の期待値を修正。該当試験と呼出先変更など3件成功。Clippy、規約検査、アプリのビルド成功。
- D:/NeNeFlow/outputs/236-definition-review/ で revise.mjs により bpmn-moddle で3組の新旧図を作成。XSD 6件成功。verify.rs で取込・保存・台帳登録・下書き保存・台帳再読込後、配置を除外したレポートに各定義名の変更が1件。冒頭の対象説明に追加3種が反映されていなかったため追記し、レポート2件と関連 Clippy・規約検査成功。参照自体の比較、全体検査・統合・申請は未実施。

```powershell
cargo test --locked -p flow_storage -p flow_review -p flow_view -p flow_edit --lib --no-fail-fast -- definition_review_ trigger_review_ global_calls_ data_store_refs_ shared_definition call_target comparison_badge
cargo test --locked -p flow_storage -p flow_review --lib -- definition_review_calls_and_store data_references_keep_declarations call_activity_reference_changes
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_storage --lib -- definition_review_calls_and_store trigger_review_reports
cargo clippy --locked -p flow_review -p flow_storage --no-deps --tests -- -D warnings
```
