# 入出力項目から接続先を選び、関連線を外す

2026-12-23 JST　[#398](https://github.com/hideyukiMORI/NeNeFlow/issues/398) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0184](../adr/0184-data-link-panel.md) · [一覧](../design/DataLinks-398.png) · [解除確認](../design/DataUnlink-398.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・112〜118・129〜132、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #397](https://github.com/hideyukiMORI/NeNeFlow/pull/397) の 3276866。手元652件と [CI 1](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51271613750)・[CI 2](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51271613929) の成功、#396 の終了、main 同期、試験用 exe・pdb・生画像の整理を確認。

## 設計と変更

- design プラグインを有効にした Claude をバックグラウンドで起動し、架空の例について /design:design-critique に相談。Canvas の画面共有は利用できず、文章で助言を得た。方向の矢印、同名の参照を識別する ID と位置、解除の独立操作、Esc 後の選択維持を採用。線は関連 ID で区別する。取り消し線の提案には確認画面と既存の取消履歴を使い、図上の強調やダブルクリック操作は追加していない。
- flow_view の F7 一覧で「関連」または L を押す。接続候補にはその項目と未接続の参照、接続済みには関連ごとの行を表示する。矢印とタブで切替、3行ずつのページ送りと Home・End に対応。データ名は作図表示の処理を共用。Tab でボタンに移動し Enter で決定。接続済みの「解除」または Delete は対象と向きを示す確認へ進み、初期選択はキャンセル。中止でその線に、確定で元の項目に戻る。12言語の文言とアクセシビリティツリーに反映。
- flow_domain の can_connect_data・can_remove_data_link と編集処理は同じ可否判定を使う。確定時にも選択・保存中・読取専用を検査し、既存の Edit::ConnectData または RemoveDataLink を1回適用する。スキーマ・依存関係の変更なし。

## 試行と検証

BelowNormal、ビルド・試験各1並列。D:/NeNeFlow/outputs/398-data-link-panel/ に試験記録を保管。

1. `cargo test --locked -p flow_view --lib -- parameter_panel modal:: action:: accessible:: store_picker_selection store_management_hit` は19件成功。同名の両端、方向、外部図を想定した同じ組の線のうち2本目だけの解除、取消、選択の復帰、読取専用、図形の重なり、保存中への遷移を確認。Clippy の複雑度指摘（12、上限10）で解除試験を分割し、only_confirmed_link_is_removed を再実行して成功。
2. `cargo fmt -p flow_domain -p flow_view`、`cargo clippy --locked -p flow_domain -p flow_view --no-deps --tests -- -D warnings`、`python -B eng/conformance.py`（違反例32件）、`cargo build --locked -p flow_app --bin flow_app --message-format=json` 成功。
3. preview.rs で実際の Editor、Controls、EditSession にキーと押下・解放座標を渡した。白紙から通常・ユーザー・手動タスク、同名のオブジェクト参照とストア参照、入出力項目を作り、出力→ストア、オブジェクト→入力の順で接続。解除の中止・確定、取消・再実行、2本をまとめて戻す2手と再実行を確認。宣言順は入力 DataAssociation_2、出力 DataAssociation_1。接続前との差は確認待ち2件、配置・データ・入出力仕様の変更は各0。保存・再開でモデル一致。編集 API で追記後に取消。印刷プレビュー HTML に工程名と開いた矢印2本。
4. Direct2D オフスクリーンで日本語1180×720の入力接続済み一覧と700×590の出力解除確認、英語960×640の150%表示、ドイツ語680×420の図面を確認。下限未満での左パレットの密集は既知の制約。
5. verify.mjs と verify.rs で4図を bpmn-moddle に通し、両端、宣言順、図形参照と経路の向きを照合。警告0、外部再保存後の Flow 比較差分0。解除と取消を確認。台帳で接続前の版を登録し、接続後を下書きから発行、旧版を下書きに復元。バックアップから別台帳へ復旧し記録とバイト列が一致。
6. reopen.rs で full.bpmn を新しい編集セッションに読み、項目一覧から L と左キーで候補へ移り、ストアを同じ入力へ追加。DataAssociation_3 が増え、比較は確認待ち1件、入出力仕様変更0。別名保存・再開で一致し原本バイト列は不変。接続済み2行目を選択して実描画し、解除確認とともに画像を照合して収載。接続前・後・外部再保存各4図と追記1図、計13ファイルで .NET XmlSchemaSet と BPMN20.xsd に適合。

実ウィンドウの物理キー・IME・読み上げ・実機印刷、各言語の話者確認は未実施。項目属性と削除、集合指定、関連の端点・折れ点変更、複数ソース、変換・代入などは残る。必須検査と統合結果は PR と親 Issue に記録する。
