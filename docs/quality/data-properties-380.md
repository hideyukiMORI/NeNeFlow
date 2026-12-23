# データオブジェクトの状態名と集合指定を編集する

2026-12-23 JST　[#380](https://github.com/hideyukiMORI/NeNeFlow/issues/380) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0175](../adr/0175-data-properties.md) · [画面例](../design/DataProperties-380.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-111・119〜123、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #379](https://github.com/hideyukiMORI/NeNeFlow/pull/379) の 24cce06。[CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51238728237) と手元599件成功、#378 終了・main 同期・一時実行物整理済み。

## 変更と試行

- flow_domain の Edit と Process に参照 ID からの状態名と集合指定の編集を追加。flow_edit の履歴に一操作ずつ格納。名前を空にすると ID なしの状態は要素を除き、ID ありは ID のみ残す。無変更なら再実行履歴を保つ。共有判定を改名・削除と共用し、共有時は定義の変更を拒否する。ストア、改名限定、読取専用、未知の ID も保護。既存 XML 形式、依存関係、比較・印刷処理は変更なし。
- Claude に /design の Canvas での視覚共有を説明し design プラグインを指定。design:design-critique 適用の回答と文章での助言あり。Canvas は利用不可。参照と定義の区別、共有件数、Tab 順を採用。一括変更は防止し、矢印は既存の移動操作に残した。
- flow_view の既存の入力欄、選択表示、コマンド、12言語を更新。F3 で参照の状態名を入力、F4 で定義の単体・集合を切替。共有時は件数と現在値を示し F4 を無効にする。条件・既定経路・サブプロセスと領域を共用し、描画と同じ表示判定でクリック先を選ぶ。公開版は読取専用のまま担当・資料操作と重ならない配置にした。
- 編集8件、画面30件成功。初回 Clippy で関数長3件、複雑度1件超過。分割の最初のパッチは同一ファイル重複指定で適用されず、まとめ直して言語検査、開閉判定、レーン追加、入力欄描画を分離。画面14件、Clippy、規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/380-data-properties/ の preview.rs で実装の Editor と EditSession を接続。白紙から受領書を追加、移動して申請書に改名後の原本を作成。受付を入力、取消、確認中に変更、空欄で解除し取消、集合に切替、取消と再実行。設定だけでデータ差分2件・配置差分0件。削除、取消・再実行・取消、再選択、別名保存、再読込後の改名・取消、原本のバイト一致、印刷 HTML の「申請書 [確認中]」とラベルの選択を確認。Direct2D の日本語1180×720・700×590と英語960×640の150%で集合記号・F3・F4 表示を確認。変更前後6件の XSD 成功。
- verify.rs で別名を持つ2参照と状態 ID pending の図を作り、集合の変更拒否と状態名「受領 & 確認」の設定・解除を別名保存。定義・別参照・ID・原本が一致。verify.mjs で単体・集合・共有状態の改名後・解除後を bpmn-moddle に渡し警告0、参照先・状態・集合を確認。再出力4件は Flow で再読込・編集再開可能、比較差分0。最終13ファイルすべて BPMN20.xsd に適合。
- 実際の入力確定経路は desktop/prompt.rs で確認。共有時の画面と周辺操作を追加検証し、4件中3件成功。編集画面を持たない言語選択でクリックが無効になった。編集画面がある場合に限って表示判定を適用し、13件、Clippy、規約検査成功。既に確認した描画とファイルの処理は変更なし。
- OS 上の実キー入力、IME、実プリンタ、全言語の目視、台帳復元、共有定義の一括変更、ストア・関連の作図は未確認または未実装。親の受入は継続。必須検査と統合結果は #380 に紐づく PR に記録。

## 検証コマンド

単一ジョブ、試験スレッド1、通常より低い優先度。描画と外部検証はビルド出力のライブラリを使い rustc で D 側に試験用実行物を作成。XSD は XmlSchemaSet と XmlReader を使用。

```powershell
cargo fmt -p flow_domain -p flow_edit
cargo test --locked -p flow_edit --lib -- data_properties_ data_authoring_
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- data_properties_ data_tool_ data_state_ tool:: canvas_text:: action:: controls:: editor::keyboard
cargo clippy --locked -p flow_domain -p flow_view -p flow_edit --no-deps --tests -- -D warnings
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- data_properties_ tool:: canvas_text:: editor::pointer::tests::data_tool_
cargo clippy --locked -p flow_domain -p flow_view -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
.\preview.exe ja-JP full.bgra 100 1180 720 ja-JP
.\preview.exe ja-JP compact.bgra 100 700 590 ja-JP
.\preview.exe en-US scaled.bgra 150 960 640 en-US
.\verify.exe
node verify.mjs
.\verify.exe back
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- data_properties_shared_ language:: accessible::
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- data_properties_hits_ language:: controls:: guide_tool:: action::
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
```
