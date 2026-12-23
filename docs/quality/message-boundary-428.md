# 境界のメッセージ受信と割込指定

2026-12-23　[#428](https://github.com/hideyukiMORI/NeNeFlow/issues/428)　親 #361　[ADR 0199](../adr/0199-message-boundary.md)

PM-001・002、ED-003〜008・012・043〜045・058・060・061・074・078・143・146・147、ARC-001・002・004・006・008・010、QLT-001・012・013、GIT-001〜004。例外、依存追加、スキーマ変更なし。

## 操作と観察

- 空の図に調整と確認のタスクを置き、各タスクを選んで H の一覧から割込と非割込を選択。配置先は下辺・上辺・左右辺の6候補から、他の図形と重ならない箇所を選ぶ。境界を選ぶと同じ一覧が割込変更になる。F2 はイベント名、F3 は文書内のメッセージ宣言。既存 ID、参照と取付先を変えずに切替、取消、再実行、取消を確認。
- 既存の単独移動・取付先削除の保護を維持。取付先を移動し、再開して同じ活動に別の境界を追加。外部からの通信と境界からの順序フローを許可し、逆方向と単独移動を拒否。受信待機分岐の制約は既存の検査を通す。
- 外部プール2つ、境界2つ、終了2つを含む8要素と経路5本。初回は下辺の境界へ上から引いた通信線の矢印が活動の裏に隠れた。反対側から新しく引く場合の折れ点をプレビューと確定で共用し、上下左右の試験を追加。手動で折れ点を取り除ける。単独移動を示唆する案内も修正。
- [1180×720 の実描画](../design/Boundary-428.png)、[680×420 の一覧](../design/BoundaryPicker-428.png)、960×640 の150%で Direct2D の画面を出力。ポインターの押下・解放、H・E・F3 のキー割当、上下キー、入力と確定は編集画面の処理を直接駆動。Claude の design プラグインで design-critique を適用。Canvas 未接続のため架空例の文章助言を受け、線種と動作名、割込の明示、割当先表示を採用。自由な吸着点選択とパネル折畳みは未実施。参照は省略可能なので未割当を保存時エラーにしない。

## 検査と試行

低優先度、ビルドとテスト各1並列。PowerShell で探索時にファイル名のワイルドカードが展開されず、ファイルを明記して再確認。編集層の cargo check は成功。Clippy で編集処理が68行、変更をまとめて61行のため、入出力集合の採番と適用を抽出。試験の63行も所属と方向に分けた。cargo fmt 後、対象4クレートの cargo clippy --locked --all-targets -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app に成功。

- `cargo test --locked -p flow_edit -p flow_storage -p flow_view -- boundary io_set event_picker message_picker message_event` は8・41・12件成功。経路修正後に `cargo test --locked -p flow_domain -p flow_edit -p flow_view -p flow_storage -- boundary_approach boundary_preview boundary_message boundary_event message_event event_picker pool_ports` は2・6・5・12件成功。対象重複あり。
- 保存・再開でモデル一致。既定値の省略だけでは比較0件、割込を変更すると対応確認待ち1件。Chrome の印刷 HTML は図1枚、イベント名、通信端を確認。台帳の現行版と復元した下書きをバックアップし、新規ファイルで復旧・再読込した内容とバイト列が一致。入力原本のバイト列も不変。
- 3画面条件と変更版を bpmn-moddle で読み、取付先、割込、宣言参照、線種と両端を照合。再保存4件で警告0、Flow の再読込で比較差分0。境界削除と取消も確認。初回3件も含め OMG BPMN20.xsd で11件成功。検証資料は D:/NeNeFlow/outputs/428-message-boundary に保存。必須検査・CI・統合結果は PR と親 Issue に追記する。

## 残件

レーンとの併用、内部境界の新設、他のイベント定義の作成、取付点変更、混雑時のラベル・線の衝突回避、移動後や再接続時の自動迂回は未達。日本語以外の表示、実機キー・IME・紙への印刷は未確認。PM-001・002 は継続。
