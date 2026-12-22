# #164　レーンのない内部プールの縦向き指定を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/164)・[ADR 0091](../adr/0091-pool-orientation.md)

ED-050、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応

#163 で向きだけを変えて切り分けた [DataStoreBehavior.connect.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/DataStoreBehavior.connect.bpmn) の原本を編集用に取り込めるようにした。flow_domain の Participant と flow_storage の形状で isHorizontal を省略／横／縦に分けて出力。false と 0 は縦。flow_view の追加操作とドメインの編集で同じレーン追加判定を使用。縦に横レーンを追加できない。縦レーンを含む図、未知の値は保存を保護。外部参加者の向きやレーン編集方式は変更しない。

## 検証

- cargo build --locked -p flow_app --bin flow_app。D の trial.rs と trial.mjs で公開例の原本から Import → 別名保存と Native 再開 → bpmn-moddle → Import。20 ID・図上7件、600×250の参加者の縦指定、データストア宣言と参照先、個別の名前、モデル一致、原本のハッシュ不変を確認。警告なし、3段階の XSD 検証合格。Direct2D の1280×720と680×420で枠・ストア・ラベル・横レーン追加の無効表示を確認。元の座標をそのまま使い回転しない。
- cargo test --locked -p flow_edit -p flow_storage -p flow_view --lib --no-fail-fast -- vertical_pool child_lane_hit participant_ orientation_omission boolean_attributes uneven_lane_history lane_reorder 17件合格（編集2、保存12、表示3）。fixtures/vertical-pool.bpmn の改名・保存・再開、明示と省略、0 と false、未対応値の拒否、レーン追加制約、既存の印刷・並べ替えを含む。
- cargo fmt -p flow_domain -p flow_edit -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格、違反例32件。外部プールの出力呼出しに残った型の不一致、画面試験の Tool の import 不足を修正。低優先度、オフライン、1ジョブ、試験1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/164-pool に保持し、統合・必要反映後に整理する。
