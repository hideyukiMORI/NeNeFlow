# #141　図形を参照する接続線とレーン集合名

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/141)・[ADR 0068](../adr/0068-edge-references.md)

ED-027、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 実装と再現

- [lane-flowNodes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/lane-flowNodes.bpmn) は #140 のライブラリで D の probe.rs を実行すると XSD に適合し、Flow では ReadOnly(Attribute)。[LabelLayouting.move.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/LabelLayouting.move.bpmn) も型付き折れ点の実例として確認。外部の原本はリポジトリに含めない。
- flow_domain の Process・編集・SequenceFlow に laneSet 名と両端の指定有無を保持。flow_storage の Qualified・ReferenceIndex で QName と元の図形 ID を照合する。出力は付け替え後の端点から図形と同じ ID を作る。external で xsi:type を名前空間込みで照合し、DC の Point は省略。図形 ID は従来通り正規化する。スキーマ変更なし。
- 自作 edge-references.bpmn に名前空間付きの前方参照を収録。cargo test --locked -p flow_storage --lib -- edge_refs qualified_ uneven_lane participant_edit_lane v1_fixture optional_label_edges が12件成功。両端の付け替え、最後のレーン削除、片端だけの指定、型の別名、既存の QName・条件式、旧版を検査。逆向き、元に存在しない再採番後の ID、未解決、異なる型など11変種は閲覧専用で書出し不可。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 成功。規約の負例32件成功。cargo build --locked -p flow_app --bin flow_app 成功。低優先度、オフライン、1ジョブ、試験1スレッド。
- D の sample・typed・forward 各組で rustc により実ライブラリを使用。原本の DocumentFile::open が Import、別名保存・Native 再読込、Node の bpmn-moddle 10 読込・保存・再読込で警告なし、再度 Flow の Import でモデル一致。原本ハッシュ不変。公開例はそれぞれ16 ID・平面5要素と26 ID・11要素、自作は22 ID・6要素。レーン集合名・図形参照の実際の参照先・折れ点の座標を各例で照合。XSD は3組×3段階すべて成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/141-edges に保持し、統合・必要反映後に整理する。
