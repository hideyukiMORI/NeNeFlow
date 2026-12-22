# タスクの入出力仕様と集合参照を別名保存する

2026-12-23 JST　[#362](https://github.com/hideyukiMORI/NeNeFlow/issues/362) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0166](../adr/0166-task-io.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-004・082・112〜114、ARC-001・002・008・010、RS-002・007・011・012・016、QLT-001・012・013、GIT-001〜004。適用例外なし。基点は main の 485f20f。対象コミット、必須検査とマージ先は #362 に紐付く PR で追跡する。

## 対応する範囲

[OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=247) 第10章と [#123 で保管した XSD](parallel-123.md#xml-schema-との照合) を照合した。公式 XSD の直接閲覧はできず、保管済みの Semantic.xsd で宣言順と既定値を確認した。flow_domain でタスクごとの入出力項目と集合、ID、名前、isCollection の明示有無、所属順を保持する。flow_storage の XML 境界で同じタスクの同方向の項目に限定する。各方向の集合が必須で、メンバーが空の集合は許す。全項目が少なくとも一つの集合から参照されなければ保存を許さない。

単一プロセス直下の通常・ユーザー・手動タスク、入出力項目と解決可能なデータ関連のある図に限定。原本を保護し、改名と別名保存だけを許す。集合の条件・相互参照、型や状態、変換、代入、複数ソース、作図、入出力仕様自体の差分表示、印刷実機は未対応または未確認。製品依存と XSD は変更していない。

## 試行と検証

- Windows の検索でパスのワイルドカードを開けなかったため実ファイルを指定。既存の関連10件と追加3件が合格。Clippy で引数5個と試験の複雑度12を指摘され、入力・出力別に集合と項目を組にし、仕様の検証を関数に分離。RS-016 で Default の導出が拒否され、初期化を明示。Clippy と規約検査（負例32件）成功。
- 他タスクの項目を指定する追加試験の初回は試料の BPMNShape 終了タグ漏れ。試料を直し再検査して正常図の取込と越境参照の保存拒否を確認。関連14件合格。未所属、重複、逆方向、未知項目、集合欠落、追加属性、未対応の子、対象外のタスク、二重宣言も保存拒否。ビルド完了前に JSON の末尾を読み失敗し、完了後のログを使用。
- D:/NeNeFlow/outputs/362-task-io/ の verify.rs、verify.mjs と6図で確認。検証プログラムの最初のリンクで Windows ライブラリが見つからず、Cargo の linked_paths を追加。minimal は [MIWG B.2.0](data-link-review-239.md) の入出力仕様部分だけを取り出し、接頭辞と入力 ID を[試料](../../crates/flow_storage/fixtures/data-links.bpmn)に合わせた。multiple は入力2項目、出力1項目、入力集合2組、出力集合1組。元の MIWG 図全体の保存は未確認。
- 2例とも原本の置換拒否と不変、移動・削除の拒否、改名、取消・再実行、差分1件、別名保存後の再読込、編集再開、印刷用 HTML の矢印2本と折れ点を確認。bpmn-moddle で参照先を照合して再出力。比較結果は2例とも0件。入出力仕様の直接照合では multiple の出力の isCollection="false" が外部再保存で省略された。XSD の既定値が false であること、Flow が明示値を維持したこと、外部でその1属性だけが省略され他の全項目が同じことを個別に検証した。原図・保存図・外部再保存図の XSD 検査6件成功。

```powershell
cargo fmt -p flow_domain -p flow_storage
cargo test --locked -p flow_storage --lib -- task_io_ data_links_
cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
