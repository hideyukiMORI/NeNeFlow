# 画面からデータオブジェクトを作図する

2026-12-23 JST　[#378](https://github.com/hideyukiMORI/NeNeFlow/issues/378) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0174](../adr/0174-data-tool.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-111・119〜122、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点 [PR #377](https://github.com/hideyukiMORI/NeNeFlow/pull/377) の d1eb96a。前件は手元596件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51235420970) 成功。#376 の終了、main 同期後に試験用 exe と pdb を整理。

![日本語の作図画面で選択したデータオブジェクト](../design/DataObject-378.png)

## 操作と検証

- flow_view の作図ツールと D キーに単体の配置を加えた。図形・名称を選択でき、図形のドラッグ、矢印移動、前後の選択、F2、削除を既存の操作で行う。位置は flow_domain の規定寸法とグリッドを使用し、共有先・改名限定の判定を編集と共用。flow_edit の Edit を使い、flow_app の新規図はデータだけでも未保存として扱う。新しい依存やスキーマ変更なし。
- Claude の design プラグインを起動し Canvas での視覚共有を説明した。design:design-critique から文章で助言を取得。Canvas は利用できず。接続の前に書類アイコンを置き、選択枠と F2 を使用。自動的にデータ関連を作成する案は対象外。順序フローの接続先からも外した。
- 初回は巡回時の借用エラー。次の ID の決定を分けて編集5件・表示17件成功。Clippy の行数超過は改名可否と書類記号を分離。作図操作・キー・既存のドラッグと狭い配置の5件成功。試験の複雑度14、準備を分けても11で、操作権限の検証を選択後に移し、対象2件、Clippy、規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/378-data-tool/ の preview.rs は既存の frame_device を使用。最初は試験側の Action の比較に Debug が必要でコンパイル不可。直接の等値比較に直した。ウィンドウなしで Editor のポインター・入力処理と EditSession を接続。白紙から「受領書」を配置、移動して「申請書」に改名、名称差分2件と配置1件、削除、取消・再実行・取消、再選択、保存・再読込・再改名と取消、印刷用 HTML と描画したラベル上の当たり判定を確認。
- 初回描画後に D の案内、図形だけの未保存判定と前後選択の有効化の不足を発見。12言語のキー表示と判定を修正しアプリ2件・表示3件成功。続いて図形があるのに要素数が0となる表示と説明を修正し、表示2件、Clippy と規約検査成功。改名限定の図と集合の操作権限も確認。
- 1180×720・700×590の日本語と960×640の英語150%を確認。修正ごとの3条件で計9件の出力を XSD 検証。画面例は最終の review-full.png。OS のダイアログ、IME と実キーボードを使った操作、印刷機、全言語の目視と台帳復元は未確認。集合と状態名の変更、ストアと関連の作図は別途。必須検査と統合結果は #378 の PR を参照。

```powershell
cargo fmt -p flow_domain -p flow_view
cargo test --locked -p flow_edit -p flow_view --lib --no-fail-fast -- data_authoring_ data_state_ data_tool_ tool::tests tool:: canvas_text:: editor::keyboard
cargo clippy --locked -p flow_domain -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view --lib --no-fail-fast -- data_tool_ editor::pointer::tests::threshold_ editor::pointer::tests::restored_grid_ tool::parallel_tool_
cargo test --locked -p flow_view --lib --no-fail-fast -- data_tool_
cargo fmt -p flow_view -p flow_app -p flow_edit
cargo test --locked -p flow_app -p flow_view --no-fail-fast -- data_tool_ late_save_ every_language_has_unique_metadata_
cargo clippy --locked -p flow_app -p flow_edit -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
cargo test --locked -p flow_view --lib -- data_tool_ description_
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
```
