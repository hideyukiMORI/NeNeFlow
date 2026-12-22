# #186　縦レーンの親子と同じ階層の別列を表示する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/186)・[ADR 0113](../adr/0113-vertical-children.md)

ED-072、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_storage の LaneSet は親の宣言位置と子集合の終了を記録。flow_domain の LaneParent が子列の連続性、上下と左右の整合、同階層の独立列との分離を確認する。親にも明示された所属は子の所属の和と照合し、直接の担当は子列で判断する。flow_view の projection は親と子の上端差を見出しに使用。縦レーンは引き続き閲覧のみ。

## 試験

- GitHub から取得した [bpmn-js の公開例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.vertical.bpmn) は git hash-object で取得時と試験後の blob 81295c8262324506e3386c7e908cf41e923d6de2 を照合。#185 の corpus.exe で工程3・線2、レーン0、未対応図形10。変更後は親1・子3・独立1、未対応図形0。親と子の工程3件をそれぞれ保持。公開例の110%表示で全見出しを確認。境界の英語名は罫線と接近し、一部の長い単語は行をまたぐ。
- [自作図](../../crates/flow_storage/fixtures/vertical-children.bpmn) は逆順の子2列と右側の独立列へ工程を1件ずつ復元。親に2件。[138%の実画面](../design/VerticalChildren-186.png) と51%の選択で「早番」を確認。公開例と自作図の XSD 合格、原本不変。いずれも編集再開と保存を拒否。MIWG A.4.1 と #185 の自作図は所属を維持。既存の横の child-lanes は Import、再開・再保存・復元成功。Claude /design は #182 で週間上限。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app。試験追加後も fmt・Clippy・規約検査と cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- vertical_ lane_ child_lane uneven_lane orientation_omission。45件と違反例32件合格。親所属の省略・重複・不一致、隣列の混入、子列の欠け、向き違いを確認。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/186-children に保持し、統合・必要反映後に整理する。
