# #171　縮小時のゲートウェイ名の重なりを補正

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/171)・[ADR 0098](../adr/0098-gateway-labels.md)

ED-057、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 再現と判断

#170 の [MIWG A.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.2.0.bpmn) は680×420・50%で選択中の分岐名が菱形と重なった。非表示で Claude /design を Canvas の説明とともに再試行し、週間上限で助言を取得できなかった。既存のイベント名の補正と Direct2D 実測で調整した。

flow_view の painter/editor.rs、editor/labels.rs で指定した外側のラベルが重なる場合に補正。斜めのゲートウェイ名は中央の縦線と同じ位置にならないよう寄せ、隣の工程や既に配置したラベルを避ける。移動距離に上限を設ける。描画とクリック領域に同じ計算を使用。保存座標、印刷、位置省略時、図形内を明示した場合は変更なし。

## D の比較と検証

- first はイベントと同じ補正で下の線を隠した。second は既存の経路ラベルの近傍探索で右端が欠け、分岐の縦線も一部隠れた。third で縦線の左右を保ち50%で小さい文字に変更し改善。固定倍率での切替をやめ、checked で実測による縮小を確認。135%で片側のみ小さくなり、文字の高さが図形を超えるときに絞った。finalcheck の標準画像は first、縮小画像は third とハッシュ一致。MIWG 原本と試験入力のハッシュも一致。
- D の描画試験に label_hit を追加。初回は試験コードの println マクロのスコープを修正。最終版で (244,264) は分岐、(433,287) は合流、(281,228) と (282,265) はラベルなし。labelled-shipping と inclusive の縮小図でも既存の記号と名称を確認。任意の密集図で全経路との重なりをなくす保証はない。34%では一部のタスク名が省略表示になる。
- cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。初回の visit_labels の複雑度11・66行はノード名の配置を分離し修正、違反例32件。cargo test --locked -p flow_view --lib -- painter::editor::labels 11件合格。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/171-labels に保持し、統合・必要反映後に整理する。
