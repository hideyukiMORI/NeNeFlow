# タスクの入出力項目を画面で確認・追加する

2026-12-23 JST　[#396](https://github.com/hideyukiMORI/NeNeFlow/issues/396) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0183](../adr/0183-task-io-panel.md) · [一覧](../design/TaskIO-396.png) · [名前入力](../design/TaskIOName-396.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・114〜118・129〜131、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #395](https://github.com/hideyukiMORI/NeNeFlow/pull/395) の c8402b7。手元646件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51266356070) 成功、#394 の終了、main 同期と検証用 exe・pdb の整理を確認。

## 設計と変更

- Claude をバックグラウンドで起動。design プラグインを有効にし、架空の一覧について /design:design-critique に読取専用で相談した。Canvas による視覚共有は利用できず、文章での助言を得た。タスク名と ID、方向別の件数、名称がない項目の明示、追加できない理由、元の選択への復帰を採用。長い一覧はストア管理と共通の3行単位のページ送りと上下・Home・End・Page Up・Page Down に対応。絞り込みと連続スクロールは未実装。
- flow_view のプロパティと F7 から開く。左右キーまたはタブで方向を選び、ID、関連数、方向内の所属集合番号を確認。「追加」か Insert で名前入力に移る。空白だけなら省略。決定時だけ Edit::AddParameter を送り、追加した行を選択する。Esc は変更せず元の一覧へ戻る。選択した工程や保存状態が途中で変わったときも再確認する。既存の12言語の表示文言とアクセシビリティツリーに反映。
- flow_domain で項目追加の可否と方向別の集合取得を公開。関連付き、読取専用、指定方向の集合が複数ある場合などは追加できない。別方向の集合には影響しない。スキーマ・依存関係の変更なし。

## 試行と検証

BelowNormal、ビルド・試験の並列度各1。D:/NeNeFlow/outputs/396-task-io-panel/ に試験記録を保管。

1. 共通化時にストア試験の Modal の取り込み不足を修正。Clippy の指摘によりアクセシブル名、一覧の操作可否、画面を開く処理、取消試験を整理。描画補助の探索時に過去の配布試験ディレクトリの一部はアクセス不可だった。既存の描画用ライブラリを使用。初回の画像を残して再描画すると作成専用の出力が同名で停止したため、修正後は v2- 名で記録。
2. `cargo test --locked -p flow_view --lib -- parameter_panel store_picker store_management_ store_assignment_ store_reference_ modal:: language:: accessible:: data_properties_ tool:: canvas_text:: editor::keyboard action::` は48件合格。分割した取消試験を再確認。初回描画後に追加した Insert 操作と使用可否の説明について対象5件成功。さらに関連済みの表示と追加拒否、5寸法での操作領域一致の2件成功。固有の対象は合計50件。別方向の集合、名前の省略と重複、読取専用、保存中の確定拒否、表示言語、ストアの選択・管理と入力も確認。
3. `cargo fmt -p flow_domain -p flow_view`、`cargo clippy --locked -p flow_domain -p flow_view --no-deps --tests -- -D warnings`、`python -B eng/conformance.py`（違反例32件）、`cargo build --locked -p flow_app --bin flow_app --message-format=json` 成功。
4. preview.rs から実際の Editor・Controls と EditSession を使い、白紙から通常・ユーザー・手動タスクを配置した。プロパティの押下・解放、入力3件と出力1件の追加、左右キー、名前入力の取消、元の行への復帰を確認。最初の入力1件だけの図との差は TaskIo 1件、配置・データ・確認待ち各0。3手ずつ取消・再実行し、保存・再開後に出力を追加して取消。原本バイト列の不変と印刷プレビュー HTML の工程名を確認した。
5. Direct2D オフスクリーンで日本語1180×720の一覧と700×590の名前入力、英語960×640の150%表示、実ウィンドウ下限未満のドイツ語680×420を描画。初回のタブ下の余白を操作案内に使い、追加不可のときは理由を示す。狭い画面の左パレットの密集は既知の制約。
6. verify.mjs と verify.rs で更新後4図を bpmn-moddle で再保存。入力・出力各集合の参照を照合し、警告0、Flow 再取込後の差分0、再編集と取消を確認。初回・更新後の各4図の変更前後と外部再保存4図、計20ファイルで .NET XmlSchemaSet と BPMN20.xsd に適合。台帳で入力1件の版を登録、4項目の版を下書きから発行、旧版を下書きに復元。バックアップから別台帳を復旧し全記録とバイト列が一致。

実ウィンドウでの物理キー・IME・読み上げ・印刷、各言語の話者確認は未実施。関連線の画面操作、属性変更・削除、複数集合への割当は残る。必須検査と統合結果は PR と親 Issue に記録する。
