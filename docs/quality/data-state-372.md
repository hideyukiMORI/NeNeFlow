# データ定義と参照ごとの状態

2026-12-23 JST　[#372](https://github.com/hideyukiMORI/NeNeFlow/issues/372) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0171](../adr/0171-data-state.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-004・117〜119、ARC-001・002・008・010、RS-002・007・011・012、CNF-002、QLT-001・012・013、GIT-001〜004。例外なし。開始時点は [PR #371](https://github.com/hideyukiMORI/NeNeFlow/pull/371) の f3e55ba。手元585件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51214868873) 成功、#370 終了と main 同期済み。既存の PR との重複なし。

## 判断と結果

- Semantic.xsd で3種類の所有者それぞれに状態が0〜1件であることを照合した。flow_domain の DataItem が状態を所有し、文書内 ID として予約する。flow_storage は所有要素の閉じタグで確定し、図と参照を解決してから未対応数を戻す。状態の読込と出力、flow_review の状態文言はタスク内の項目と共用する。依存、スキーマ、版の変更なし。
- [関連を含む試料](../../crates/flow_storage/fixtures/data-links.bpmn)で、定義に状態 ID と日本語・特殊文字、参照に名前、ストア参照に空の状態を指定。改名後の保存と再読込が一致。状態の ID、名前、空要素の有無を個別に変えると各1件。[配送図](../../crates/flow_storage/fixtures/data-shipping.bpmn)を同じ定義の2参照に変更して、片方の状態と位置を変更。業務差分1件と配置1件で、配置除外後は対象の参照だけが残る。
- 重複、子、本文、未知属性、別名前空間、不正な所属は保存できず、文書内 ID 衝突は読込拒否。初回の保存27件合格。表示側の同名フィルタは該当0件で、印刷は下記の実出力で確認。Clippy の複雑度11を2か所で検出。終了処理と比較試験を分けて16件、Clippy 合格。CNF-002 が型の同居を検出したため Kind を別ファイルに移し、規約検査（負例32件）と Clippy 成功。
- D:/NeNeFlow/outputs/372-data-state/ の verify.rs と verify.mjs で既存の #370 の検証を拡張。初回は rustc が flow_view の依存を解決できず、Cargo 出力の手続きマクロ DLL のディレクトリも検索先に含めた。XSD は .NET が空の名前空間と判定したため MODEL の URI を明示して検証した。
- 定義「草案」、ストア参照「保管」、オブジェクト参照が名前付きと空の2例で原本置換拒否と原本不変、移動・削除拒否、タスク改名・取消・再実行、差分1件、別名保存、再読込、編集再開を確認。印刷用 HTML の改名、点線の矢印2本と折れ点を照合。bpmn-moddle の警告0件、関連の参照先と各状態が一致。再保存後にデータと関連が完全一致し差分0件。原本、別名保存、外部再保存の XSD 計6件合格。
- 状態名の画面・印刷表示、実機印刷、作図・編集、ストア定義の状態、型と変換は未達。必須検査と統合結果は #372 の PR で追跡する。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_storage
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- data_state_ data_links_ data_collection_ data_store_refs_ data_review_ property_state_ data_references_
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage --lib --no-fail-fast -- data_state_ data_links_ data_references_
cargo fmt -p flow_storage
cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
