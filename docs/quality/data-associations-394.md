# タスクの入出力とデータ参照を結ぶ関連の作成と削除

2026-12-23 JST　[#394](https://github.com/hideyukiMORI/NeNeFlow/issues/394) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0182](../adr/0182-data-associations.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・112〜118・129・130、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #393](https://github.com/hideyukiMORI/NeNeFlow/pull/393) の 105e771。手元642件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51263304541) 成功、#392 終了、main 同期、D 側の検証用 exe と pdb の整理を確認。

## 変更

- flow_domain の DataConnection で工程、項目、データ参照の ID と方向を指定する。同一タスクの指定方向の項目を検査し、既存の参照先の確認と経路計算を使う。入力はデータからタスクへ、出力は逆に結び、両端の図形を明示する。重なる図形、長さゼロの経路は拒否する。
- 宣言はタスクの順に、各タスクでは入力の後に出力を置く。図面は従来の重なり順の最後に追加し、保存のために既存の線を引き直さない。削除は指定した関連だけを対象とする。対象外の種類のタスクの property を含み、最後の線を外すと再保存できなくなる図では削除を拒否する。
- flow_edit の Edit::ConnectData と Edit::RemoveDataLink を既存の履歴に追加。DataAssociation_n は他の文書内 ID と照合して採番し、取消後の別操作で再利用しない。関連付きで許す操作をこの二つと改名・中止に限定し、読取専用・複数プロセス・深い階層の制限を維持。flow_storage は既存の入出力経路を使い、試験だけを追加。依存関係とスキーマに変更なし。

## 試行と検証

他セッションに配慮して BelowNormal、ビルド・試験はともに並列度1。最初の整形で試験データの座標の y 欠落、次のコンパイルで試験用 ID の一時値の借用期間不足を検出。座標を明記し、ID を変数に保持して解消。

1. `cargo test --locked -p flow_edit --lib -- data_association_ data_properties_guard_scope_and_target task_parameter_` は5件成功。通常・手動タスクで後の工程から先に接続し、先頭工程に出力、入力の順に追加。宣言と重なりの順、取消・再実行、再開後と履歴分岐後の採番、線をすべて外した後の元の図との一致を確認。逆方向、別工程の項目、データ定義、存在しない参照、ID 衝突、読取専用、図形の重なりと関連付きの移動を拒否。
2. `cargo test --locked -p flow_storage --lib -- data_links_ task_parameter_` は14件成功。外部図の既存の折れ点と図形参照を残したまま入力関連を追記して再読込。追加分は比較で対応確認待ち1件。既存の入力と出力を順に外しても property とデータ参照が残る。誤所属、順序違反、未対応属性などの原本保護を確認。
3. flow_domain・flow_edit・flow_storage の cargo fmt、cargo clippy --locked の --no-deps --tests -- -D warnings、python -B eng/conformance.py（違反例32件）、cargo build --locked -p flow_app --bin flow_app --message-format=json が成功。
4. D:/NeNeFlow/outputs/394-data-associations/ の verify.rs をビルド済みライブラリにリンク。白紙からユーザータスク、入力・出力各1件、データオブジェクトとストアの参照を作成。出力だけを接続して保存・再開し、入力を追加。その後出力、入力の順に外す。4図でモデルの再読込一致と原本バイト列不変、印刷プレビュー HTML の点線と開いた矢印の数を確認した。入力だけと両方向の図の比較は対応確認待ち1件、入出力仕様の差分0件。
5. verify.mjs で bpmn-moddle に渡して4図で警告0。sourceRef と targetRef、DI の両端と向きを確認し、再保存した4図を Flow に取り込んで関連の一致と差分0を確認。再編集と取消で復帰。前後計8図で .NET XmlSchemaSet による BPMN20.xsd 検証に合格。
6. 入力だけの図を台帳に登録し、両方向の図を下書きから発行。旧版を下書きに復元。バックアップから別の台帳を復旧し、現行版、下書き、再開後の全記録とファイルのバイト列が一致。

画面からの項目と関連の編集、関連の端点や折れ点の変更、変換・代入、複数ソース、物理印刷の確認は残る。必須検査と統合結果は PR と親 Issue に記録する。
