# #175　境界イベント名と折りたたみ記号の干渉を減らす

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/175)・[ADR 0102](../adr/0102-boundary-labels.md)

ED-061、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 縮小表示と選択

[MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) を使用。Claude /design を非表示で起動し Canvas の説明を添えて相談したが週間上限。flow_view の painter/diagram.rs で折りたたみ記号の余白を確保。painter/editor.rs、editor/caption.rs と labels.rs は DI に位置のある名前とない名前のどちらも取り付け辺と文字寸法から配置し、選択範囲と描画で同じ計算を使用。

## D の実描画と検査

- #172 では縮小時に作業名と長い境界イベント名、折りたたみ記号とサブプロセス名が重なった。first は縮小時にイベント名の全文が読めたが縦線の一部が隠れた。[自作図](../../crates/flow_storage/fixtures/boundary.bpmn) では明示的なラベル位置がなく、上の名前がタスク名を隠した。
- second で活動の辺と出口を避けてから空き位置を探索。公開図52%と140%、自作図61%と150%で両イベントと経路、記号を確認。処理分割後の verify も4画像のハッシュ一致。[自作図の680×420](../design/Boundary-175.png)。小さい図ではサブプロセス名を短縮。高さが足りないと記号のみ。任意の折れ線や画面の端での重なりは保証しない。印刷や保存の変更なし。
- 公開図の (234,177) と (244,286)、自作図の (255,181) と (270,282) で label_hit が各イベントの ID と一致。線やタスクの4点はラベルなし。2図とも試験後に原本とハッシュ一致。
- cargo fmt -p flow_view → cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_view --lib -- painter::editor::labels painter::editor::caption boundary_event subprocess_visibility、違反例32件・関連16件合格。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/175-labels に保持し、統合・必要反映後に整理する。
