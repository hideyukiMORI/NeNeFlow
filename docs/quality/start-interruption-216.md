# #216　イベント起動時の割込指定の往復・比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/216)・[ADR 0141](../adr/0141-start-interruption.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-090、FR-018、ED-004〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。

## 結果

#215 の interrupt.bpmn は以前 ReadOnly(Attribute)。flow_storage で親のイベント起動を確認して isInterrupting を解釈し、flow_domain に明示値を保持。省略は規格の true。flow_review で有効値を比較し、flow_view は通常の開始・折畳み記号ともに非割込を破線円で示す。境界の cancelActivity は独立。通常開始への明示属性の保護、不正値の拒否を検証。独自スキーマ変更なし。

D:/NeNeFlow/outputs/216-start-interruption/ の verify.rs、verify.mjs と画面記録を使用。

- true、1、false、0 は全て Import。元の上書きを拒否し、改名・展開・折畳み・別名保存後のモデル一致を確認。
- bpmn-moddle で8件を再保存し、警告0、割込値と展開状態を照合。全件再取込可、差分0、再出力可。入力4、出力8、外部再保存8件が BPMN20.xsd に合格。
- interrupt216-open、fold、true と review216-compare を描画。非割込は左上に破線円、割込は実線円。印刷用 SVG でも検査。比較は変更1件、両側の指定と開始点 ID・親 ID を表示。折り畳んだ子の変更番号は図に付かない。実機印刷・新規配置は未確認。

## 検証

低優先度・1ジョブで以下を通過。関連44件、規約検査の負例32件。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_review
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --lib --no-fail-fast -- subprocess message_start numeric_boolean boolean_attributes boundary_ japanese_report inner_annotations
cargo build --locked -p flow_app --bin flow_app
```
