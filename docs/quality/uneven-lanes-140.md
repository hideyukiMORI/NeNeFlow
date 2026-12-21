# #140　高さが異なる横レーンの入替

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/140)・[ADR 0067](../adr/0067-uneven-lanes.md)

ED-026、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更と確認

- flow_domain の Lane と process/editing/lanes で高さの一致条件を外した。隣どうしの上下入替では各レーンの原点から別々に変位を計算。読み込みと同じ位置検査を通し、空のレーンが隙間の工程を巻き込む場合も所属の変化で拒否する。flow_edit の履歴試験と flow_storage の自作図 uneven-lanes.bpmn・保存試験を追加。スキーマ変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。cargo test --locked -p flow_edit -p flow_storage --lib -- lane_ participant_edit_lane v1_fixture で編集4・保存11件成功。上下操作の一致、逆操作、Undo/Redo、追加削除、ラベルと工程の変位、配線、子工程、重なり・幅差・所属矛盾の保護、旧版のバイト列を確認。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py。初回 Clippy で新規試験の複雑度13を指摘、座標照合を分離し再検査成功。規約の負例32件成功。変更した uneven_lane_shift も再度成功。
- cargo build --locked -p flow_app --bin flow_app。D の shift.rs で DocumentFile の Import → 上下入替 → 別名保存 → Native、shift.mjs で bpmn-moddle 10 の読込・再保存・再読込（警告なし、22 ID、平面6要素）→ Flow の Import で編集後モデル一致。原本ハッシュ不変。XSD は原図・保存・外部再保存の3件成功。高さ160と240、隙間20、ラベルの縦位置120と350、矢印の縦位置340→180を照合した。
- 実描画 swapped.png（1280×720、134%）と swapped-compact.png（680×420、62%）で上下の所属と矢印、文字の分離を目視確認。縦・階層レーンは範囲外。次の候補として bpmn-js 公開例 lane-flowNodes.bpmn の laneSet 名・図形参照と waypoint の型を確認した。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/140-lanes に保持し、統合・必要反映後に整理する。
