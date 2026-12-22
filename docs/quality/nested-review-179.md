# #179　多段の埋め込みサブプロセスを閲覧

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/179)・[ADR 0106](../adr/0106-nested-review.md)

ED-065、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 親・子・孫と順序フロー

flow_storage の ReferenceIndex と Scopes で階層ごとの親を記録。内側から戻った後の工程、外側への接続、境界の取り付けを確認。多段では階層を越える順序フローを拒否する。flow_domain の visible_nodes と visible_flows は折りたたんだ親の下のサブプロセスにも非表示を伝える。多段は読取専用。XML の深さ制限は維持。

## 試験

- [bpmn-js の二重の例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) が OutsideProcess から ReadOnly(Diagram) へ。8要素3線。注釈と関連線、反復の記号は未再現。自作 nested.bpmn は ReadOnly(Structure) の8要素5線。D の set.rs で2件とも保存・編集再開を拒否、原本不変と XSD 合格。first で2図を1280×720と680×420に描画。[自作図109%](../design/Nested-179.png) と公開図135%で階層を確認。自作図40%では名称が内枠や工程に重なる。
- cargo fmt -p flow_domain -p flow_storage → cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app 成功。cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- nested_review subprocess_ subplane call_activity collaboration_review boundary_event invalid_ids_and_process_scope bounded_structure は編集5、比較5、保存24、表示6で40件。違反例32件合格。低優先度・オフライン・1ジョブ・1スレッド。

## 共通読取の変更後に外部33図を再集計

#176〜179 は全工程・線の所属、表示対象と読取資格に影響する。#148 の [bpmn-js 25件](lane-declaration-order-148.md) と #169 の [MIWG 8件](miwg-reference-169.md) を同じ実ビルドで検査。初回はDの試験コードを書き出した後に旧 set.rs を誤ってコンパイルし、絶対パスに保存用の接頭辞を付けて OS 123。corpus.rs に揃え、対象原本へ書き込まずメモリ上で比較した。report33.txt に全件の結果を保存。

- Import 18件。04、07、10、15、18、19、21、22、25、31、32、39、40、55、56、A.1.0、A.2.0、A.3.0。編集再開、write_bpmn → read_bpmn の全モデル一致。
- ReadOnly 15件。05、06、12、24、29、33、36、37、38、54、A.2.1、A.4.0、A.4.1、B.1.0、B.2.0。すべて直接保存と編集再開を拒否。
- 33件とも原本バイト不変、開けない図0件。全図の視覚一致や BPMN 全体の適合率を示す試験ではない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/179-nested に保持し、統合・必要反映後に整理する。
