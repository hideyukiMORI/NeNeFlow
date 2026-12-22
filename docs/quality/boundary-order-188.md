# #188　工程より先に宣言された境界イベントが隠れるのを防ぐ

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/188)・[ADR 0115](../adr/0115-boundary-order.md)

ED-074、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[bpmn-js の公開図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.bpmn)で #187 の画像ではタスクに隠れた境界イベントの上半分が、修正後は109%で上下とも見える。ReadOnly のまま3工程・2経路・親と4レーン維持。元のファイルは不変。

- flow_view の projection::paint_order を編集・比較・印刷で共有。クリックは逆順。添付先を持つ可視要素を最後に描き、各区分の相対順は維持。モデル・DI・キーボード巡回順に変更なし。
- boundary.bpmn と、その Host を2つの境界イベントの後ろへ移した図で、実装の DocumentFile::open → Import → 編集再開・write_bpmn → read_bpmn の一致、各7工程・4経路と XSD を確認。D の描画用ビルド初回は pointer.rs の借用不足 E0308。修正して再実行。1280×720、150%でメッセージと時計の全体を確認。タイトル等の上70行を除き画素が一致。印刷HTMLは svg 開始タグ以降が一致。
- 低優先度・オフライン・1ジョブ・1スレッドで cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_view --lib -- boundary_ diagrams:: subprocess_ collaboration_review_pool。11件と規約違反例32件成功。宣言順2通り × 40・100・150%で重なる部分・外側・タスク本体の選択、親の開閉とモデル順を確認。物理印刷は未実施。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/188-order に保持し、統合・必要反映後に整理する。
