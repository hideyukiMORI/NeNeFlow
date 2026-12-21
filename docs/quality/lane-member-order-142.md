# #142　レーン内の工程参照順の保持

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/142)・[ADR 0069](../adr/0069-lane-member-order.md)

ED-028、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 再現・変更・試験

- [公開例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/lane-flowNodes.bpmn) の D 上の別コピーで flowNodeRef だけを Task → Other_Task にした。変更前の #141 のライブラリと D:/NeNeFlow/outputs/141-edges/prior.rs で Import → 別名保存すると Other_Task → Task に戻った。図の処理順・所属は同じだが XML に差分が生じる。
- flow_storage の LaneSet が記載順を取得し、flow_domain の Process が lane_of で求めた所属と照合。入出力参照と共通の並び更新を使用し、追加・移動・削除で残る参照の並びを保つ。保存処理の独自集計は廃止。スキーマ変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。初回は追加した試験の FlowNode::placed の Result 処理漏れで E0308。修正後 cargo test --locked -p flow_edit -p flow_storage --lib -- lane_ participant_edit_lane v1_fixture explicit_ edge_refs_follow が編集4件、保存20件成功。自作図の順序、上下入替、追加・削除、転属と復帰、重複や所属矛盾の保護、明示入出力、分岐優先順、旧版を確認。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app 成功。規約負例32件成功。
- D の order.rs・order.mjs で再現用コピーを取り込み、別名保存、Native、bpmn-moddle 10 読込・再保存・再読込（警告なし、16 ID・平面5要素）、Flow の Import でモデル一致。工程の宣言は Other_Task → SequenceFlow → Task、レーン参照は Task → Other_Task を確認。原本ハッシュ不変。XSD は3段階すべて成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/142-members に保持し、統合・必要反映後に整理する。
