# #174　取り付け先と境界イベントの一体移動と保存

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/174)・[ADR 0101](../adr/0101-boundary-edit.md)

ED-060、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 保存と編集

[MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) と [OMG 表10.90](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=283)・[受信タスクの制約](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=327) を確認。flow_domain の Attachment で所属と座標を検査し、イベント中心が取り付け先の四辺から半単位以内なら移動時のずれを維持する。移動・削除・レーン・スコープ・イベント待ちの制約を更新。flow_storage は3種の定義、参照と割込みの明示・省略を保持。レーン併用、内部の境界イベント、複数トリガーや独自属性、イベント待ちの分岐先の受信タスクへの取り付けは保護。単独移動・新規配置は対象外。

## 検証

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py（違反例32件）、cargo build --locked -p flow_app --bin flow_app 成功。追加テストの複雑度14を移動と削除に分け、再度 Clippy・規約検査を通過。cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- boundary_event event_gateway message_tasks subprocess_ subplane move_keeps uneven_lane lane_reorder sequence_attributes は編集9、比較6、保存24、表示6の45件合格。#172 の保護例は再保存と不正な取り付け・定義・配置の保護に拡張。低優先度、オフライン、1ジョブ・1スレッド。
- 公開図は #172 の閲覧から Import。D の trial.rs で別名保存・Native 再開一致、bpmn-moddle で41 ID、図上18件、8線、両イベントの参照先・定義・割込みを確認。警告なし。再出力は Import。厳密比較の差は数量と補償の既定値、triggeredByEvent と parallelMultiple の偽、cancelActivity の真の省略、フォント11.0 → 11。期待値のみこの差を除き normalized.rs で一致。move.rs でサブプロセスを右10、下5へ移動、境界2件とラベルの追従、取り付け先削除拒否、日本語への改名、別名保存再開一致。原本不変。原本の XSD は #172、保存・外部・移動後の3件も合格。
- 自作 boundary.bpmn の cancelActivity を0にした D コピーで別名保存・Native 再開、bpmn-moddle で28 ID、図上11件、P1D と両イベントを確認。再出力は Import で厳密一致、警告なし。原本不変と XSD 3件合格。[別例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/properties.bpmn) は set.rs に1件の名前を配列展開で渡して失敗。ファイル名を直接指定し ReadOnly(Diagram) 5工程・保存拒否、原本不変を確認。縮小時の名称の重なりは別課題。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/174-boundary に保持し、統合・必要反映後に整理する。
