# #166　送信・受信タスクと受信待ちの分岐

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/166)・[ADR 0093](../adr/0093-message-tasks.md)

ED-052、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更内容

[OMG BPMN 2.0.2 §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=327) の待機先の混在禁止を確認。flow_domain に送受信の種類と方向、待機方式を分岐単位で検査する WaitBranches を追加。flow_storage では messageRef と明示した非起動、既存のタスク属性を保持する。flow_edit の新規配置対象外。flow_review では向きの違いが要確認。flow_view の12言語の種類名を追加して画面と印刷はイベントと封筒の描画を共有する。

![返信を受信して受領を通知](../design/MessageTasks-166.png)

## 検証記録

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py と cargo build --locked -p flow_app --bin flow_app 成功、違反例32件。初回の種類名の宣言位置の誤り、描画関数の引数5個を修正。試験追加時の複雑度12は接続試験を分離。全体読取が途中で省略されたため試験関数のみ読んで分割。オフライン、低優先度、1ジョブ・試験1スレッド。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- message_tasks message_refs message_event event_gateway intermediate_print manual_task typed_tasks unnamed_tasks message_round_trip 合格。編集2、比較4、保存20、画面7の計33件。名前省略、同じ名前空間の接頭辞、明示した0、参照欠落・異種・空白なしの空値、送受信方向、混在、追加流入、未対応の実装先、起動、印刷の封筒と名称領域を確認。
- fixtures/message-tasks.bpmn を D の trial.rs で Import → 別名保存 → Native で再開。bpmn-moddle で33 ID、図上13件、両タスクと参照先・待機の分岐・期間を検証。外部再出力でも警告なし、モデル一致、原本不変。3段階で XSD 合格。1280×720の Direct2D 画面で送受信を区別。680×420の42%では「返信を受信」「受領を通知」が末尾1字で改行する。#161 で確認した Claude /design の利用上限が継続。
- D の set.rs で bpmn-js [2](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/MoveElements.eventBasedTargets.bpmn) と [7](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/features/rules/event-based-gateway-outgoing-edge.bpmn) は未対応のイベント等で ReadOnly(Structure)、[3](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/EventBasedGatewayBehavior.bpmn) は待機1本で EditRules、[5](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/task-types.bpmn) は混在図で Diagram。追加の [拡張1](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/extension/custom.bpmn)・[拡張2](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/extension/camunda.bpmn) は各3工程2線で Extension。これら6図は保存拒否。[複合図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/ordering/wrong-di-order.bpmn) は OutsideProcess 44行で取込不可。各原本不変。
- 追加の公開例と包含分岐の事前調査は一括のコマンドが Windows の長さ上限で起動できず、3組に分割。D の extra.txt に記録。包含分岐の例3図は InvalidSource または InvalidTarget、1図は読み取り専用。

起動、実装先、外部呼出し、実行、配置ツール追加は範囲外。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/166-messages に保持し、統合・必要反映後に整理する。
