# #225　分岐・合流の自動ラベルを下端の線から離す

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/225)・[ADR 0150](../adr/0150-gateway-labels.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-097 / 098、ARC-001 / 002、QLT-012 / 013、GIT-001〜004。適用例外なし。

#224 の guide.png で縦線と「選択」が重なった。Claude /design を非表示で Canvas の視覚共有も明記して試したが週間上限で助言なし。flow_view の投影で名前があり明示座標のないゲートウェイだけを抽出し、表示中の順序線の両端を確認。下端からさらに下に延びる線に対し、斜めなら反対側、縦なら分岐を左、合流を右に配置。画面描画・衝突判定と印刷 SVG で共用。端に収まらない場合は画面で反対側も試す。元の XML は変更なし。

D:/NeNeFlow/outputs/225-gateway-labels/ で #224 の外部再保存図に合流名を足し、Direct2D で表示。normal.png（包含76%）、compact.png（排他40%、DPI 125%）、both.png（並列53%）で分岐と合流の文字が線と分離。包含の印刷で幅130の文字領域は中心99と561、対象の縦線170と490から6の間隔。明示位置、横端、上端、スクロールと画面端の反例を確認した。画面内に十分な空間がない場合や他の交差線すべては対象外。実機印刷、全体検査・統合・申請は未実施。

低優先度・1ジョブで関連40件、規約検査の負例32件が成功。

```powershell
cargo fmt -p flow_view
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_view --lib -- gateway_ implicit_ label_ print:: condition_
```
