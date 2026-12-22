# #161　位置指定のないイベント名を表示範囲に収める

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/161)・[ADR 0088](../adr/0088-implicit-labels.md)

ED-047、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 修正と試験

#160 の図を680×420の全体表示で開くと、「処理を打ち切る」の末尾がプロパティ欄に隠れた。#133 の明示座標のあるラベルと別に、位置情報なしの描画が図形の左から無制限に続いていた。flow_view の painter/editor.rs、caption.rs と labels.rs を修正。図形の下に既存の文字計測で中央揃えし、左右の余白を確保する。横にスクロールして図形が外れた場合は端に固定しない。高さ不足時は1行に短縮。名称や座標は保存し直さない。

![位置省略時の終了イベント名](../design/Implicit-161.png)

- Claude を非表示で /design と Canvas の視覚共有の説明付きで起動したが週間上限。既存の省略処理で実描画を比較。D の preview、updated、result、compact96 で1280×720と680×420を比較した。
- 初回112幅では長文が左隣のタスク右下に重なり、72では右端の短い文の最後1字が次の行に残った。88と96で当該短文は1行。96を下限とし、縮小時の既存の文字枠と合わせた。長文は省略を明示。左端の8文字例で末尾1字が折り返されることはある。任意の密集図での衝突回避までは保証しない。
- 初回の差分指示で else 節が欠けたため適用失敗。対象行を確認して再適用。Clippy の試験複雑度超過は横位置と折り返し幅を分けて解消。
- cargo fmt -p flow_view;cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py;cargo test --locked -p flow_view --lib -- implicit_origin event_label_clears label_picking property_caption abbreviated_conditions と追加の implicit_width で合計6種類合格。変更した幅のみ再検証。違反例32件。cargo build --locked -p flow_app --bin flow_app。オフライン、1ジョブ、試験1スレッド、低優先度。
- 3件の BPMN のハッシュに変更なし。明示位置のある fixtures/intermediate.bpmn の画像、通常サイズと短文のそれぞれの調整前後の画像を比較した3組で SHA256 一致。右端の短文は result-compact と compact96-compact を照合。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/161-implicit に保持し、統合・必要反映後に整理する。
