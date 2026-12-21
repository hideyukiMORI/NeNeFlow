# #187　横の親子レーンと同階層の独立行を閲覧する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/187)・[ADR 0114](../adr/0114-sibling-lanes.md)

ED-073、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 取込調査

#186 の直後に近い構成の bpmn-js 公開例6件を GitHub から取得。D:/NeNeFlow/outputs/186-children/related にテキストで保存。DocumentFile を呼ぶ #186 の corpus.exe を使用。編集保護と入力バイトの不変も確認。無作為標本ではない。

| 追加の公開例 | #186 時点と今回の変化 |
| --- | --- |
| [lanes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.bpmn) | ReadOnly、レーン0 → 親1、子3、独立1 |
| [SubProcess-collapsed.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/replace/SubProcess-collapsed.bpmn) | Import、再保存・復元・再開成功 |
| [collapsed-subprocess.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/ordering/collapsed-subprocess.bpmn) | ReadOnly、別平面にグループ |
| [ordering-subprocesses.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/ordering/ordering-subprocesses.bpmn) | Syntax 2行6列。XML 宣言前に改行。修正せず拒否 |
| [collapsed-subprocess.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/collapsed-subprocess.bpmn) | ReadOnly、実行用・エスカレーション参照 |
| [SplitLane.nested.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/SplitLane.nested.bpmn) | ReadOnly、実行用、横1行と工程2件 |

## 変更と検証

- flow_storage の LaneSet と flow_domain の LaneParent が、横の親子と独立行の併存を識別。行の重なりはこの閲覧用の構成でのみ1単位まで許容。子の連続性、両端、親の所属と子の所属を照合し、工程の中心が2行に入る場合は採用しない。flow_view は見出しの幅を各行の左端と工程から求める。座標変更なし。既存の編集用の配置検査を維持。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app。試験追加後に fmt・Clippy・規約検査と cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- vertical_ lane_ child_lane uneven_lane orientation_omission sibling_lanes。47件と違反例32件成功。幅・高さの不整合、2単位の重なり、工程の所属競合を確認。低優先度・オフライン・1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/sibling-lanes.bpmn)と公開例 lanes.bpmn は XSD 合格。実装でそれぞれ親と葉3・4行を確認。縦の親子と A.4.1、#185 の自作図は所属維持。既存の child-lanes は Import・再開・保存成功。元ファイル不変。[112%の実画面](../design/Siblings-187.png)と47%の工程選択を確認。公開例109%で全レーンを確認したが、タスクより先に宣言された境界イベントの一部がタスクに隠れる。別課題として分離。Claude /design は #182 で週間上限。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/187-siblings に保持し、統合・必要反映後に整理する。
