# #180　展開したサブプロセスの見出しを内訳に重ねず表示する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/180)・[ADR 0107](../adr/0107-subprocess-headings.md)

ED-066、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_view の projection::HeadingLimits が直下の工程の上端を親 ID または呼出先のプロセス ID ごとに集計。painter/editor と editor/pointer が見出しに使える高さを共有し、最大27、14未満では名前を省略。枠の選択で確認できる。図の座標と印刷は変更なし。

## 試験

- #179 のビルド依存で実描画。nested の 1280×720 は前回と PNG のハッシュが一致。[680×420 の40%表示](../design/Nested-180.png)で外枠と内枠、工程名を分離。subprocess 40%、calls 44% で単層と折りたたみ記号を確認。[MIWG B.1.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.1.0.bpmn) 1740×980 の77%で展開呼出の名前も確認。英語の長い単語の分割、イベント名と隣のタスクが接近する箇所は残る。4原本のハッシュ一致。Claude /design は #175 で週間上限。
- cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_view --lib -- subprocess_ child_lane_hit subplane_ collaboration_review_pool painter::editor::caption。11件と規約違反例32件に合格。呼出先の宣言が先でも内訳を選択でき、倍率と階層で上限が変わる。オフライン、低優先度、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/180-headings に保持し、統合・必要反映後に整理する。
