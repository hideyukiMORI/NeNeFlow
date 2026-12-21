# #156　外部図の複数行名を一行欄に表示

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/156)・[ADR 0083](../adr/0083-property-labels.md)

ED-042、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

#155 の680×420の実描画で、名前の「注文」の下に「確認」の上端だけが見えていた。flow_view の painter/editor.rs と caption.rs に限定し、名称・担当の一行欄を実測で短縮する。CRLF、改行・タブ、Unicode の改行は表示上の空白に変え、連続する通常の空白はそのまま残す。編集、アクセシビリティ、保存形式、作図ラベルの行構成には触れない。

- 低優先度・直列で `cargo fmt -p flow_view && cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings && python -B eng/conformance.py && cargo test --locked -p flow_view --lib -- property_caption task_prefix task_lines task_uses_measured child_lane_hit localized_delete_warning` の各コマンドを実行。Clippy と規約検査（負例32件）成功、対象6件成功。前段のビルド依存を使い、変更後の flow_view を直接描画した。
- D に用意した child-lanes.bpmn の複製と、長い日本語名・タブ・改行入り担当名を含む複製のハッシュを前後で照合。ともに一致。[680×420](../design/Properties-156.png) と1280×720で図中は2行、右欄は「注文 確認」。長い名称は F2 の手前で「注文 確認 お届け先と…」、担当は「事前 準備」。各フレームで選択中の名称が読込直後と一致し、改行が残ることを検査した。
- #150 の /design 週間上限中は従来の文字測定と省略記号を使用。右欄での空白表示だけでは改行位置は識別できない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/156-property に保持し、統合・必要反映後に整理する。
