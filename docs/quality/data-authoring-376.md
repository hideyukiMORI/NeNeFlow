# データオブジェクトを白紙から一操作で追加する

2026-12-23 JST　[#376](https://github.com/hideyukiMORI/NeNeFlow/issues/376) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0173](../adr/0173-data-authoring.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-111・119〜121、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点 [PR #375](https://github.com/hideyukiMORI/NeNeFlow/pull/375) の 253502b。前件は手元591件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51232894256) 成功。#374 終了と main 一致を確認後、試験用 exe、pdb、PNG と重複する生の画面出力を整理した。

## 実装と検証

- flow_domain の Edit::PlaceData に DataPlacement を渡し、flow_edit の既存の採番器と履歴で2要素を一度に追加。図形は既存の配送図と同じ36×50。明示ラベルは移動量に合わせる。独立した同名の定義と参照は一緒に改名・削除する。定義に固有の状態がある場合は削除せず、共有先の名前が画面に出ているときは個別改名を拒否する。flow_view と改名判定で使用する定義名と状態名の選択を flow_domain に集約した。依存とスキーマに変更なし。
- 編集8件、保存18件、表示9件、Clippy と規約検査（負例32件）成功。共有定義、明示ラベルの移動、取消・再実行、取消後と文書再開時の ID 予約、無効座標、順序フロー端点への指定拒否、サブプロセス内の配置・移動拒否、閲覧専用を確認。
- D:/NeNeFlow/outputs/376-data-authoring/ の verify.rs、verify.mjs。EditSession::blank から単体と状態名付き集合を作成し、一回の取消で白紙に戻し再実行。ファイル保存、再読込、移動と改名の比較は各例で定義と参照の名称が2件、配置1件。再開後にもう1個追加して別名保存、元ファイルの不変と削除・取消を確認した。#372 のデータ関連がある図は参照の改名と追加を拒否した。
- 印刷用 HTML の名称2件と状態の有無を照合。bpmn-moddle で参照先、集合、状態、日本語・特殊文字と図形位置を確認。警告0件、再保存・再読込後にデータ一致、差分0件、編集再開可能。初回、別名、外部再保存の XSD 計6件合格。
- 逆順で既存のデータにサブプロセスと外部プールを重ねる場合を追加調査。工程側の追加・移動も同じ矩形判定で拒否するよう修正した。関連11件、Clippy と規約検査に合格。必須検査と統合結果は #376 の PR を参照。
- 編集 API の検証。画面からの作図・選択、作成済み状態と集合の切替、ストア・データ関連の作成、実紙、台帳復元は未対応または未確認。画面での受入には数えない。

```powershell
cargo fmt -p flow_domain -p flow_edit -p flow_view
cargo test --locked -p flow_edit -p flow_view -p flow_storage --lib --no-fail-fast -- data_authoring_ data_state_ data_collection_ subprocess_
cargo clippy --locked -p flow_domain -p flow_edit -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
cargo fmt -p flow_domain -p flow_edit
cargo test --locked -p flow_edit --lib -- data_authoring_ subprocess_ pool_
cargo clippy --locked -p flow_domain -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
```
