# #213　イベントサブプロセスの起動指定を読み分ける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/213)・[ADR 0138](../adr/0138-event-trigger.md)・[受入表](process-modeling-206.md)

PM-001・002、FR-017、ED-006、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。

## 実測

D:/NeNeFlow/outputs/147-boolean/set/ の case24、case29 から triggeredByEvent の値だけを変更した派生入力を作成。D:/NeNeFlow/outputs/213-event-trigger/ に before.rs、after.rs、件数、レポートを保存。比較後も元バイトが同じことを照合。

| 外部図 | true → false の変更件数 | true → 1 の変更件数 | 保存保護 |
| --- | --- | --- | --- |
| 24　開始イベントなし | 0 → 1 | 0 → 0 | ReadOnly(Diagram) |
| 29　メッセージ開始 | 0 → 1 | 0 → 0 | ReadOnly(Structure) |

flow_storage の入力境界で型に変換し、flow_domain の FlowNode に保持する。flow_review は同じノードの要確認事項を一件として扱い、配置非表示でも旧・新の起動指定を記載。11種類の要確認の判定を NodeChange にまとめて件数と理由を同期。従来の省略・false の出し分けを維持し、イベント起動・不正指定は書出しを拒否。スキーマ変更なし。起動の制約検証、点線枠、編集は未完了。

## 検証

Clippy の認知的複雑度は最初に pending_node で11、続いて新規試験で13、分離途中で11。重複判定を共通化し、表記同値の試験と不正入力・変更理由の試験を分けた。以下が通過。低優先度・1ジョブ、関連13＋56件、負例32件。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_storage -p flow_view
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_review --lib --no-fail-fast -- subprocess_ execution_review boolean_attributes numeric_boolean japanese_report layout_filter loop_markers call_activity boundary_ signal_ escalation_ link_event timer_ conditional_ message_event error_event
cargo build --locked -p flow_app --bin flow_app
```
