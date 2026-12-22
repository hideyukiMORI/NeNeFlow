# #234　タスクの種類別に実装方式を比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/234)・[ADR 0159](../adr/0159-task-implementation.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-106 / 107、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- 取得済み Semantic.xsd の123、1226、1356、1381、1551行周辺と bpmn-moddle の型定義を確認。flow_domain の NodeKind に既定値を集約し、FlowNode 側の取込可否と実効値を同じ判定で処理。#233 の XML 出力と比較表を利用。実際の連携処理は行わない。
- flow_storage の試験で4種類に対し ##WebService・##unspecified・urn:example:stock の明示と省略を照合。実装方式が異なる場合だけ確認待ち1件。汎用・手作業・並列分岐への誤指定は読取専用。従来の未対応例を serviceTask の operationRef に変更し、旧例は取込可能になることを別途確認。保存11件・比較1件、Clippy、規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/234-task-implementation/ の example.mjs で bpmn-moddle を使い2組の省略・既定の明示・URI への変更を生成。verify.rs で6図とも編集用取込と再出力後の一致を確認。各組の既定値の明示と省略は差分0、URI への変更は2件ずつ。原本と保存版の BPMN20.xsd 検証12件成功。プロパティでの指定、新規グローバルタスク、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_review -p flow_domain -p flow_storage
cargo clippy --locked -p flow_review -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_review --lib --no-fail-fast -- task_implementation business_rule_ typed_tasks_ message_tasks_ service_task user_task task_type
cargo build --locked -p flow_app --bin flow_app
```
