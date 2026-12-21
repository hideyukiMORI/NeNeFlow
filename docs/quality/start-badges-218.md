# #218　折畳み時の開始記号の変更番号

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/218)・[ADR 0143](../adr/0143-start-badges.md)・[受入表](process-modeling-206.md)

PM-001・002、FR-019、ED-088、ARC-001 / 002 / 008、RS-002 / 011 / 012、QLT-012 / 013、GIT-001〜004。適用例外なし。

flow_view の投影で開始点を特定し、比較図に枠と独立した番号を保持。折畳み時の開始記号にだけ子の番号を付ける。開始記号のない子孫には適用しない。比較項目、保存スキーマに変更なし。

#216 の実画面で割込変更は表に1件あって図上に0件。Claude /design は非表示で依頼、週間上限で回答なし。D:/NeNeFlow/outputs/218-start-badges/ に Direct2D の記録を保存した。

- badge218-compare は割込変更だけ、badge218-two は割込変更と改名で左上に1、右上に2。badge218-expanded は左に展開した開始点、右に折畳み記号として同じ番号を1回ずつ表示。
- 枠の改名・移動と割込変更の単体例は、配置差分の表示時に枠1–2と開始点3、非表示時に枠1と開始点2。展開後は比較レポートを作り直して子の番号を重複表示しないことも確認。

低優先度・1ジョブで以下を通過。関連9件、規約検査の負例32件。展開例の比較入力を揃えた後に該当1件と静的検査を再確認。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view --lib --no-fail-fast -- diagrams:: labels::layout_filter badge_ event_subprocess
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_view --lib -- folded_start_numbers_are_independent_of_parent_and_layout
```
