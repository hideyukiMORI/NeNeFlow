# #211　外部プロセスの実行指定の比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/211)・[ADR 0136](../adr/0136-execution-review.md)・[受入表](process-modeling-206.md)

PM-001・002、FR-016、ED-033、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。

## 結果

D:/NeNeFlow/outputs/147-boolean/set/ の外部図 05・06・33・36 と、isExecutable="true" だけを一箇所変更したメモリ上の試験入力を比較。原本は読取専用。D:/NeNeFlow/outputs/211-execution-review/ に before.rs、after.rs と比較結果を保存した。

| 入力 | 変更前 | 変更後 |
| --- | --- | --- |
| true → false | 全4図で0件 | 全4図で各1件。配置を除いても残る |
| true → 1 | 全4図で0件 | 全4図で0件 |

flow_storage が正規化した指定を flow_domain のプロセス ID ごとに保持。flow_review で業務差分に分類し、flow_view は図形のない差分を別の図形に貼らない。協調図は partners.bpmn のプロセス宣言順を逆転し、Repairs だけの変更がレポートに残ることを検証した。省略時の扱いと不正値の分類は ADR を参照。不正値の原文比較や実行検証は対象外。読取専用の保存拒否を確認。保存形式の変更なし。

## 検証

初回の Clippy で scope が62行。既存の集計関数に統一して60行以内に収め、次を通過。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_storage -p flow_view
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_review --lib --no-fail-fast -- execution_review process_names collaboration_comparison boolean_attributes numeric_boolean japanese_report layout_filter
cargo build --locked -p flow_app --bin flow_app
```

関連試験13件、規約検査の負例32件。単一ジョブで実施。Ready 前の全体検査、統合、配布、申請は未実施。
