# 入出力集合の任意項目、実行中の項目と対応集合

2026-12-23 JST　[#366](https://github.com/hideyukiMORI/NeNeFlow/issues/366) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0168](../adr/0168-io-rules.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-114〜116、ARC-001・002・008・010、RS-002・007・012、QLT-001・012・013、GIT-001〜004。適用例外なし。基点は [PR #365](https://github.com/hideyukiMORI/NeNeFlow/pull/365) の f901f0f。前件は手元576件、[CI 成功](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51202017417)と main 同期、#364 終了を確認し、検証用 exe と pdb を削除。

## 対象と結果

[表10.61、10.62](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=248) と [Semantic.xsd](parallel-123.md#xml-schema-との照合) を参照。flow_domain で集合ごとの部分集合と、同じ仕様に属する反対側の集合の ID を検査。flow_storage で宣言順と参照順を保持。flow_review は任意・実行中・対応集合を各方向別に出力する。既存の読取専用の試料は有効な任意項目を正常例へ移し、集合外への参照を拒否する反例も用意した。スキーマと依存関係に変更なし。

- 6種類の参照を一つずつ除いたとき、各1件の仕様変更。改名後の再読込、重複、同じ仕様の別集合の項目、未解決の集合、方向と順序違反を検査。保存19件、表示1件、Clippy、規約検査（負例32件）、アプリのビルド成功。
- [#362](task-io-362.md) の試料をメモリ上で変更して bpmn-moddle の出力順を調査。D:/NeNeFlow/outputs/366-io-rules/ の verify.rs・verify.mjs と原図、保存図、外部再保存図で再現した。3例とも原本の置換拒否と不変、移動・削除拒否、改名・取消・再実行、変更1件、別名保存と再開、印刷用 HTML の矢印2本・折れ点、外部ツールの参照解決と警告0件を確認。
- subsets（部分集合）と paired（入力側の部分集合と相互参照）は外部再保存後も再取込でき、仕様一致、差分0件。full（6種類併用）の外部再保存だけは inputSetRefs が optionalOutputRefs より前に移り、XSD が optionalOutputRefs で拒否した。原図3件、Flow 出力3件、外部再保存2件の計8件は XSD 成功。
- 最終点検で順序違反の一部だけが比較用に残る可能性を見つけ、該当仕様の収集を中止するよう修正。試験追記時の差分不一致は整形後の行を照合して修正。保存19件、Clippy、規約検査とビルドを再確認。実際の back-full.bpmn の保存拒否、仕様の比較が対応確認待ち1件になること、ほか2例が差分0件のままであることを確認。
- 差分検査で見つかった下記コマンド記録の末尾空白を削除。外部ツール側の順序違反は未修復。自動補完、ルールの実行、変換・代入、入出力の作図、実紙印刷は対象外。最終コミット、手元の必須検査、CI、マージ先は #366 に紐付く PR を参照。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_view -p flow_storage
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- task_io_ data_links_
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
