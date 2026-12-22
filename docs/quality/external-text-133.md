# #133　外部図の工程名とイベントの表示

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/133)・[ADR 0060](../adr/0060-external-text.md)

ED-019、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 経緯と検証

- #132 の公開例の実描画で、88%でも長いタスク名が欠け、開始円の下端がラベルの背景に隠れた。Claude の /design（Canvas）への同件の相談は #132 記録のとおり週間上限。DirectWrite と既存ライブラリの測定機能を確認。差分生成補助の括弧誤りは適用前に修正。
- 実測で収まらない場合に既存の小さい書式を使い、省略処理を共用。イベントの外に置かれたラベルは円を隠す分だけ離す。描画・選択で同じ位置を使用し、原文や BPMN の座標は不変。入力形式、スキーマ、依存の変更なし。
- D に取り出した公開例を実描画。fit（1280×720）で長い工程名は3行で全文表示。680×420（33%）で S…de のような短縮がわかりづらいため工程名は先頭を優先し、数字列の途中で切らない処理に変更。50%未満で位置指定のあるノード名も小さくした。再描画 readable の通常幅は fit と SHA-256 一致。縮小時は Scan… 等の表示とイベント円を確認。極端な縮小では接近した経路のラベル、選択ハンドルと文字が重なる場合がある。
- 低優先度、オフライン、1並列。`cargo fmt -p flow_view`、`cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings`、`cargo build --locked -p flow_app --bin flow_app` は初回・調整後成功。`cargo test --locked -p flow_view --lib -- task_lines task_uses task_prefix event_label abbreviated_conditions label_picking compact_condition route_caption crowded_caption` 9件成功。`python -B eng/conformance.py` 負例32を含め成功。
- 再ビルド後に独立した非表示の Windows 試験 PID で #132 と同じ UI Automation 操作を実施。6工程6経路から F2 で改名して別名保存、改名箇所以外は #132 の出力と全文一致、原本ハッシュ不変、XSD 合格。物理キーと読み上げは未確認。
- 次の外部図候補として bpmn-js-examples の modeler/resources/newDiagram.bpmn と diagram.bpmn、bpmn-js の test/fixtures/bpmn/simple.bpmn の raw URL を照会したが Web 経由で取得できず、試験件数に含めない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/133-text に保持し、統合・必要反映後に整理する。
