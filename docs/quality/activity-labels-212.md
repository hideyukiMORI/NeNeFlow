# #212　縮小した活動の条件と既定経路の識別

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/212)・[ADR 0137](../adr/0137-activity-labels.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-087、ED-003〜008、ARC-001 / 002 / 008、RS-002 / 011 / 012、QLT-012 / 013、GIT-001〜004。適用例外なし。保存形式・印刷処理の変更なし。

## 再現と修正

#210 の task.bpmn を680×420、40%で表示すると中央の「条件式…」が下の既定経路付近に移動し、既定ラベルまで押し下げる。flow_view の painter/editor.rs と labels.rs で、自動配置の略記が中心から離れた際、条件のひし形があるなら同じ頂点の外接矩形を選択対象にする。表示・選択は同一の列挙を使う。外部の明示ラベルは元の座標を尊重する。

Claude /design は非表示で依頼したが週間上限で回答なし。実描画を確認。D:/NeNeFlow/outputs/212-activity-labels/ に Direct2D の試験コード・画面・印刷用 HTML を保存。#210 の2図を使用した。

- pick212-compact.png で x=239 の y=202、230、259 はそれぞれ Flow_2、Flow_3、Flow_4。初回は y=259 に何もないと仮定し失敗。ここに既定ラベルが戻ったため画面と照合し、既定ありと解除後で期待を分けた。
- pick212-small.png では既定解除により y=259 は該当なし。中央を選択してプロパティの amount > 1000000 を照合。通常寸法1280×720の2枚も出力。印刷のひし形2個、斜線1個と解除後0個を確認。
- fixed212-gateway.png で #208 の包含分岐3本を x=246 の走査で順に検出。fixed212-explicit.png では外部ラベル中心を (282,22) とした派生入力が画面 (245.6,157.2) で Flow_3 を返す。指定した位置では縮小時に本文末尾と法務確認の上辺が重なった。明示位置の視認性は別途要改善。

## 実行

Clippy 初回は visit_labels 67行。占有領域の収集を分けた後に以下を通過。関連17件、負例32件。低優先度・1ジョブ。全体検査、統合、公開、申請は未実施。

```powershell
cargo fmt -p flow_view
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view --lib --no-fail-fast -- painter::editor::labels:: route_kind::
cargo build --locked -p flow_app --bin flow_app
```
