# #208　順序フローの始点記号

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/208)・[ADR 0133](../adr/0133-sequence-markers.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-085、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。65e20b7 からの開発版で検証。未統合。

## 対象と確認方法

[OMG BPMN 2.0.2 §8.4.13](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=125) の図8.33と8.34を確認。既存の FlowSource と条件から flow_view の RouteKind を決める。作図・比較・印刷 SVG の3経路で頂点計算を共有し、外部図の折れ点、元 XML、業務比較には変更を加えない。既定経路の取込・編集は引き続き排他と包含に限定。

[法務・経理確認例](inclusive-authoring-207.md)の外部再保存版を gateway.bpmn とした。分岐をタスクに置き換えて default を外し、条件を2本残した対照を activity.bpmn とした。D:/NeNeFlow/outputs/208-sequence-markers に入力と実測を保管。両方が BPMN20.xsd に適合し、Flow の Import で開けた。

| 入力 | 印刷 SVG の斜線 | 小ひし形 |
| --- | --- | --- |
| 包含、条件2本、既定1本 | 1 | 0 |
| 活動、条件2本、通常1本 | 0 | 2 |

## 試行と結果

- 同じ点から3方向へ分岐すると斜線が中央線を横切り、ひし形が重なることを再現。始点に余白を取り短い区間では記号を縮小。先頭の重複点は飛ばす。長さのある区間がなければ記号を描かない。
- 最初の調整では40%表示時に斜線が条件ラベルの下に隠れた。記号の領域をラベル配置に加えると条件が別の線へ移ったため、斜線の寸法を調整し、50%未満で左右余白を詰め、枝番号には縮小時の文字サイズを使った。日本語680×420と英語680×436（125%）で x=246、y=180〜314 を走査し、上から Flow_2、Flow_3、Flow_4 を選択。trim208、hit208、lastreview208 の PNG と印刷 HTML を出力。
- 低優先度・単一ジョブの cargo fmt -p flow_view、cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 合格。cargo test --locked -p flow_view --lib で始点・メッセージ・ゲートウェイ印刷・比較投影7件、修正時に始点3件、最終の始点・ラベル17件が合格。重複あり。
- 比較画面は1280×720と680×420を確認。小さい画面で変更番号が集中すると別の番号や線を隠す場合が残る。明示ラベルの位置変更、活動の default 取込、物理印刷、全体ゲートは未実施。
