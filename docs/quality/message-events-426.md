# メッセージ開始・中間受信・中間送出・終了を選んで作図する

2026-12-23　[#426](https://github.com/hideyukiMORI/NeNeFlow/issues/426)　親 #361。[ADR 0198](../adr/0198-message-events.md)、[4種類と通信線](../design/MessageEvents-426.png)、[種類の一覧](../design/EventPicker-426.png)。

PM-001・002、ED-003〜008・012・043〜045・089・090・099・100・102・143・146、ARC-001・002・004・006・008・010、QLT-001・012・013、GIT-001〜004。例外なし。依存・スキーマ変更なし。

## 変更

flow_domain と flow_edit は既存の配置とメッセージの参照操作を4種に適用する。開始と終了は通常の開始・終了と採番を共用、中間受信は Catch、中間送出は Throw。通常の埋め込みサブプロセスへのメッセージ開始の配置を拒否する。外部図も保存可否を検査する。

flow_view は H またはパレットのメッセージで種類を選択し、確定後に配置する。E は従来の中間受信。F2 は名称、F3 は宣言の作成・選択・変更・解除。未割当も有効で、他のイベントや通信線の参照に影響しない。架空の案で design:design-critique に相談し、受信と送出の塗り分け、役割の説明、キー表示を採用。Canvas は利用できず文章だけ。選択中のパレットも図本体と同じイベント記号を描く。

## 試行と確認

- `cargo test --locked -p flow_edit -- history::messages` 6件成功。共有・変更・取消・再実行・採番、メッセージの向きと順序フロー、削除に伴う切断、通常のサブプロセスでの新規配置を照合。
- `cargo test --locked -p flow_storage -- event_subprocess message_event message_start message_end` 8件成功。既存のイベントサブプロセスを含む。追加の `message_start_in_an_ordinary` 1件で triggeredByEvent が false と省略の両方で通常のサブプロセスにあるメッセージ開始を読取専用とし、書出しを拒否した。
- 初回の Clippy で有効条件の判定が行数を超えたため注釈の条件を分離。`cargo test --locked -p flow_view -- event_picker message_picker tool::parallel_tool editor::keyboard message_event` 11件成功。最小画面でのキー・ポインター、一覧のページ移動、配置前の選択、接続操作、印刷を確認した。対象4クレートの fmt、Clippy（--all-targets -- -D warnings）、規約と負例32件、flow_app ビルド成功。
- D の専用領域で Controls、Editor、EditSession によるキーとポインターの操作。白紙から外部プール2つ、受信2個と送出2個、通信線4本と順序フロー3本を作成。宣言を方向別に共有し、割当の取消・再実行、保存・再開の一致を確認。1180×720、680×420、960×640の150%を Direct2D で描画。Chrome ヘッドレスで印刷 HTML の1ページ、4イベント名と通信線の端点を確認。
- 中間送出だけを新しい宣言に切り替え、比較差分は参照変更と宣言追加の2件。取消・再実行、別名保存、原本バイト不変、台帳の下書き、現行版、旧版復帰、バックアップ復元・再開と台帳バイト一致を確認。3条件と変更後の4件を bpmn-moddle で解析・再出力。種類と定義、参照、線の両端を照合。警告・Flow 再取込の比較差分0。再編集で送出の削除と連動する線の削除・取消を確認。前後8件が .NET XmlSchemaSet で BPMN20.xsd に適合。必須検査と CI は PR に記録する。

## 残件

境界イベントとイベントサブプロセス自体の新規作図、呼出可能な開始種別の網羅、通信線へのメッセージ割当、全言語、実機入力・紙への出力は未対応または未確認。実際の受送信は行わない。
