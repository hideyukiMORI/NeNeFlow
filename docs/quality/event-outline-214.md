# #214　イベントサブプロセスの点線と開始記号

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/214)・[ADR 0139](../adr/0139-event-outline.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-088、ED-006 / 008、ARC-001 / 002 / 008、RS-002 / 011 / 012、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。

## 投影と試験

flow_domain の開始イベント・イベント起動判定、flow_view の親別の開始記号集計を共通化。展開時は子を描き、折畳み時は左上に一意な開始記号、下辺に展開記号を置く。通常の枠と名称を区別。規格の図10.30・10.31に従う。保存仕様・入力保護の変更なし。

D:/NeNeFlow/outputs/214-event-outline/ に Direct2D 試験コードと出力を保存。#147 の case29 を展開し、isExpanded だけを false としたコピーと、それを通常起動にしたコピーを作成。case24 は開始イベントが欠けた別例。

- frame214-open、fold、regular、missing、small を出力。fold は90%と33%で点線枠・封筒・展開記号を分離。展開時と開始点なしでは左上に記号を追加しない。
- review214-compare で通常とイベント起動を比較し、両側で同じ変更番号1、旧版に実線、新版に点線と封筒、下段に両方の起動指定を確認。新版で長い英字 ID の末尾1文字が折り返される。比較範囲の定型説明も順序フローに限定した古い表現が残る。
- 外部2図は読取専用で印刷不可。印刷可能なメモリ上のモデルを使い、SVG で枠・開始記号・展開記号を検査した。開始なし・種類未指定・複数・通常の各反例も確認。実プリンタ、非割込開始、外部文書の保存は未確認。

## 検証

Clippy 初回は描画関数61行。展開記号を切り出して通過。低優先度・1ジョブで関連16件、規約検査の負例32件。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain
cargo clippy --locked -p flow_view -p flow_domain --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view -p flow_domain --lib --no-fail-fast -- subprocess_ event_subprocess node_kind:: event_mark boundary_
cargo build --locked -p flow_app --bin flow_app
```
