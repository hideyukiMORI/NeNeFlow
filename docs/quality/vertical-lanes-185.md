# #185　複数プロセスの縦レーンをプール別に閲覧する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/185)・[ADR 0112](../adr/0112-vertical-lanes.md)

ED-071、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_storage の LaneSet がプロセスごとに直下の集合の所有者を記録する。flow_domain の Lane は向きと所有者を保持し、既存の上下方向の行判定を縦レーンでは左右方向に適用。プロセス別に所属の宣言と照合する。flow_view の projection、viewport と painter/editor は列の上端を見出しに使い、直下の工程までの高さを上限とする。縦レーンは単層だけを閲覧し、印刷・保存は不可。

## 試験

- #184 の調査から [MIWG A.4.1](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.4.1.bpmn) の2集合を確認。[bpmn-js の縦レーン例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.vertical.bpmn) も GitHub から読み、親と子に重複した所属があるため別課題に分離。Claude /design は #182 で週間上限。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py と cargo build --locked -p flow_app --bin flow_app。D の corpus.exe で [自作図](../../crates/flow_storage/fixtures/vertical-lanes.bpmn) は3列に計4工程、XSD 合格。A.4.1 の3列は4・5・2件で各工程の所有者と一致。未対応図形6→0、拡張38件は保護。A.4.0・B.1.0・B.2.0 は5・2、8・7、24・18のまま。全5件で保存と編集再開を拒否、原本のハッシュ一致。
- first で115%の A.4.1 と[122%の自作図](../design/Vertical-185.png)を確認。51%では見出しが省略記号だけになり、低い列の見出しに小さい文字を使うよう修正。second で3見出し全文と選択時の所属表示を確認。ほか4枚の画像は first と一致。A.4.0 と B.1.0 は #184 の画像とも一致。
- 修正と試験追加後の fmt・Clippy・規約検査と cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- lane_ child_lane uneven_lane participant_ collaboration_review call_activity orientation_omission vertical_ boolean_attributes。56件と違反例32件成功。横との混在、列の重なり、別プロセスや別列の参照、真偽値0、クリック範囲を検証。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/185-vertical に保持し、統合・必要反映後に整理する。
