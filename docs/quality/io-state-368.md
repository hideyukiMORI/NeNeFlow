# 入出力の項目ごとに状態を保持・比較する

2026-12-23 JST　[#368](https://github.com/hideyukiMORI/NeNeFlow/issues/368) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0169](../adr/0169-io-state.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-114〜117、ARC-001・002・008・010、RS-007・012、QLT-001・012・013、GIT-001〜004。適用例外なし。基点は [PR #367](https://github.com/hideyukiMORI/NeNeFlow/pull/367) の b6d5091。前件は手元579件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51205559671) 成功後に統合し、#366 終了と main 一致を確認。検証用 exe と pdb は削除し、[最初の3件の実績](https://github.com/hideyukiMORI/NeNeFlow/issues/361#issuecomment-7973066159)を親 Issue に記録。

## 検証

- Semantic.xsd の tDataInput、tDataOutput、tDataState と既存のタスク内の所属検査を照合。flow_domain の IoParameter が状態を所有し、文書 ID の確認に状態 ID も含める。flow_storage で取込と保存、flow_review で比較と変更表、flow_view で試験用項目の構築を更新。スキーマと依存の変更なし。
- 保存22件・表示1件合格。タスクの改名、再読込、任意 ID と名称、状態の追加・削除・改名・ID 変更、空要素、重複、未知の属性・子、本文、所属違反を確認。Clippy が XML 読込の複雑度12を検出したため、入力の後に出力を宣言する検査を項目と集合で共通化。Clippy、規約検査（負例32件）、保存22件、アプリのビルド成功。差分検査で指摘されたコマンド記録の末尾空白を除去した。
- D:/NeNeFlow/outputs/368-io-state/ の verify.rs と verify.mjs。[前件](io-rules-366.md)の subsets から、named は ID と特殊文字を含む状態・名前だけの状態、empty は ID だけの状態・空の状態を作成。別の入力項目は状態なし。D ドライブの応答待ち中はキューと対象プロセスを確認し、同じ検証を重ねずに待機した。
- 2例とも原本置換拒否・不変、移動・削除拒否、改名、取消と再実行、差分1件、別名保存と編集再開、印刷用 HTML の矢印2本・全折れ点に合格。bpmn-moddle での再保存は警告0件。状態と各所有者を照合し、Flow の再取込で入出力仕様一致・差分0件。原図・保存図・再保存図で XSD 6件成功。
- property、データオブジェクト参照・ストア参照側の状態、型、変換と代入、状態を設定する作図操作、紙での実測は対象外。最終 HEAD と必須検査、CI、マージ先は #368 の PR を参照。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_view -p flow_storage
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- task_io_ data_links_
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage --lib -- task_io_ data_links_
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
