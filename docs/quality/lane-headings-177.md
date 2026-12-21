# #177　左端の工程とレーン見出しの重なりを避ける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/177)・[ADR 0104](../adr/0104-lane-headings.md)

ED-063、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 配置

#176 の [MIWG A.4.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.4.0.bpmn) で Lane 1 と開始イベントが重なった。flow_view の projection::lane_headers で左端の工程までの距離から8を引き1〜96に収める。画面とクリック判定、既存 SVG で共用。painter/editor.rs と caption.rs は狭い見出し名を実測し、labels.rs で見出しにかかるイベント名に空き位置を探す。モデルと保存処理に変更なし。

## 試験

- D に uneven-lanes のタスクと線を左へ68移した tight を作成。first で幅44の見出しと SVG 2行・名称を確認。公開図の93%は開始イベントと見出し名を分離できたが34%は英語の縦折り返しが欠けた。狭い場合は末尾の番号を残して短縮。second は試験用依存の世代差で rustc E0460、画像なし。cargo build --locked -p flow_app --bin flow_app で揃えた。finalcheck で見出し直下のイベント名が番号にかかり、placed で見出しを避けるよう補正した。1280×720 と680×420 の公開図で確認。34%では内訳のラベルが近く、タスク名も一部省略。Claude /design は #175 で週間上限。
- first と placed の tight 2枚と child-lanes 1枚は画像ハッシュ一致。公開図と child-lanes の原本不変。[狭い2行の自作図](../design/LaneHeadings-177.png)。
- cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_view --lib -- lane_ painter::editor::caption participant_prints（9件）。見出し回避追加後、同じ fmt、Clippy、規約検査と cargo test --locked -p flow_view --lib -- painter::editor::labels::（13件）。合計22件、違反例32件合格。34%・93%・150% の選択と図の不変を検査。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/177-headings に保持し、統合・必要反映後に整理する。
