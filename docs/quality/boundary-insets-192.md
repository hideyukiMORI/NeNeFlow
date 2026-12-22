# #192　境界イベントと取付先タスク名の重なりを縮小表示でも避ける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/192)・[ADR 0119](../adr/0119-boundary-insets.md)

ED-078、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

#191 の signal.bpmn を680×420、40%にすると「注文を確認」の最終行が境界イベントの下に隠れた。flow_view の projection::TaskInsets は可視の添付イベントを取付先 ID で引き、最寄りの辺の食い込み比率を記録。辺ごとに最大値を採り、種別・ループ記号の予約寸法と大きい方を使う。画面・比較の NodeSymbol と印刷 SVG が同じ文字領域を参照する。方向判定は境界名の配置とも共有。工程・記号を移動せず XML と選択の処理は不変。

- 開始時 CPU 83%。通常権限での CIM 取得が拒否されたため再確認、11%へ低下。低優先度・オフライン・1ジョブ・1スレッド。cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。試験追加後に同検査と cargo test --locked -p flow_view --lib -- boundary_ diagrams:: task_ loop_ signal_event。17件、違反例32件成功。四辺・同辺複数・倍率40/100/150%、過密時の非負寸法、比較の左右、印刷寸法、既存の反復記号を確認。
- D の #191 の依存ライブラリと更新した描画コードで4画面を出力。[40%の実画面](../design/BoundaryInsets-192.png)では「注文を…」と省略し、重なりを解消。109%で全文表示、上下両方に境界イベントがある図は61%で全文表示。境界なしの escalation.bpmn は #190 と上70行を除き画素一致。文字領域が極端に狭い場合は表示を省略。重なった記号同士の再配置はしない。Claude /design は #182 で週間上限。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/192-insets に保持し、統合・必要反映後に整理する。
