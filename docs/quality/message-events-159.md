# #159　メッセージ開始・終了と外部プールの接続

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/159)・[ADR 0086](../adr/0086-message-events.md)

ED-045、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 実装

flow_domain の MessageDirection を使い、メッセージの受信元・送出先を外部プールに限定。通常の終了は従来どおり接続元にできない。メッセージ終了からは破線のみ開始できる。flow_storage の参照索引をイベント定義確定時に更新し、順序フロー・メッセージフローそれぞれの規則を適用する。flow_edit は新規配置を行わない。flow_view のドラッグ・選択・印刷・12言語表示と flow_review の種別比較を変更した。

![注文書の受信と集荷依頼の送出](../design/MessageEvents-159.png)

## 試験

- GitHub の bpmn-js 公開例を調査し D の set.rs で原本保全と制約を確認。[ReplaceConnectionBehavior.message-sequence-flow.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/ReplaceConnectionBehavior.message-sequence-flow.bpmn) と [collaboration-message-flows.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/collaboration-message-flows.bpmn) は内部プロセス2件のため ProcessCount。[多段例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) は OutsideProcess。[反復等を含む図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/activity-markers-simple.bpmn) は9工程を読取専用で開き、書出しを拒否。複数内部プロセスの編集・イベントサブプロセスは対象外。
- fixtures/message-events.bpmn を cargo build --locked -p flow_app --bin flow_app でビルドした実装で開き、別名保存、再開、bpmn-moddle 再出力、再取込。trial.rs と trial.mjs で31 ID・図上12件、2つの messageRef、フロー4端点、モデル一致、原本ハッシュ不変、警告なしを確認。原本、保存後、外部出力が XSD 検証合格。
- Direct2D による1280×720と680×420の実描画で一重の太さと封筒、ラベル、選択時の種類を確認。縮小時はプロパティでも判別できる。既存の画面規則を継承。前回の Claude /design 上限時間内のため再試行なし。
- cargo test --locked -p flow_storage -p flow_edit -p flow_review -p flow_view --lib --no-fail-fast -- message_event intermediate_ message_refs message_history message_remove message_round_trip message_preview report_the_original_flow_location editor::connection::tests 合格（編集3、比較3、保存11、画面11の計28件）。UIの接続ハンドルと編集結果、逆向き拒否、付替え、印刷での線幅と封筒を含む。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格、違反例32件。初回は印刷とツール記号の関数長を超過し、タスク印刷の分離と座標の共通化を実施。再検査で残った1行超過は菱形の4辺の反復で解消。オフライン、低優先度1ジョブ、試験1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/159-endpoints に保持し、統合・必要反映後に整理する。
