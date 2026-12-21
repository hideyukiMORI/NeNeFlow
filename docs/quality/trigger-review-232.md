# #232　メッセージなどの共通定義の比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/232)・[ADR 0157](../adr/0157-trigger-review.md)・[受入表](process-modeling-206.md)

PM-001・002、FR-003〜007、ED-102 / 105、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- #231 の試用版 d5bdff2 の確認を追記。D:/NeNeFlow/outputs/231-nested-boundaries/ の trial-results.txt に22例の編集開始・書出し再読込・印刷データ生成を記録。18と19は参照先だけが差分1件。増分 bundle の検証成功。109課題・111コミットの試用時点。
- flow_domain の TriggerValue は種類、名称、コードを借用。flow_review は比較対象の前後の宣言をまとめ、注釈と共通の changed_pairs で ID 順に処理。種類違い・片側だけの定義は確認待ち、同一 ID と種類の属性変更は1件。flow_view では独立した図形がない行を番号の貼付先から除く。flow_app は定義 ID 重複を通知。
- 初回115件のうち3件は旧仕様の件数で失敗。ID 変更で参照1件と旧新定義2件を確認する試験に更新し、同条件のエラーも含む4件成功。Clippy の関数68行の指摘で比較範囲の集計を1回の走査に集約。関係24件成功。
- D:/NeNeFlow/outputs/232-trigger-review/ の revise.mjs で bpmn-moddle により4組を生成。verify.rs で比較表に対応済みの定義まで未対応と出ることを検出。件数表示も TriggerValue と共通の判定に直し、45件と Clippy、規約検査（負例32件）成功。カテゴリーと値だけ未対応2件の対照例を含む。
- checked.rs で更新前後8図の取込、更新後の出力再読込、台帳の現行版と下書き再読込、配置を除く差分を確認。メッセージ「回答」→「納期回答」、シグナル名、エラー E-504→E-503、エスカレーション E-01→E-02 が各1件。全組で未対応モデル0件、BPMN20.xsd 検証8件成功。カテゴリー、グローバルタスク、データストア定義、実機印刷、全体検査・統合・申請は未達。

```powershell
cargo check --locked -p flow_app
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_review -p flow_storage -p flow_view --lib --no-fail-fast -- trigger_ review_ comparison_ message_ signal_ escalation_ error_event annotation_ labels::
cargo test --locked -p flow_review --lib -- refs_change
cargo test --locked -p flow_review -p flow_storage --lib -- refs_change trigger_review annotation_review execution_review message_flow_ref process_name documentation_review
cargo test --locked -p flow_review -p flow_storage -p flow_view --lib --no-fail-fast -- refs_change trigger_review annotation_review execution_review message_flow_ref process_name documentation_review data_object annotation_removed labels::
cargo build --locked -p flow_app --bin flow_app
```
