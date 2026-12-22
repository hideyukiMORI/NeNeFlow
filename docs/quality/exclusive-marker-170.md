# #170　排他ゲートウェイの記号の非表示

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/170)・[ADR 0097](../adr/0097-exclusive-marker.md)

ED-056、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 表示・保存

[OMG の BPMNShape](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=403) と [MIWG A.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.2.0.bpmn) を確認。flow_domain の FlowNode と flow_storage の Shape で省略・真・偽を識別し、排他のみ保存する。flow_view は NodeSymbol に折りたたみと記号の表示状態を渡し、編集・比較画面と SVG の記号を同じ関数で選ぶ。flow_review は表示が変わった場合に配置差とする。通常の排他の × は維持する。

## 検証

- #169 の原本は宣言対応後も ReadOnly(Attribute)。非表示を外した試験用コピーだけが Import だった。今回の trial.rs で原本を Import、別名保存・Native 再開で一致。bpmn-moddle で39 ID・図上17件、9線、2か所の非表示、分岐3本と合流後1本を確認。警告なし。再出力も Import。厳密比較の差はタスク既定値と gatewayDirection の Unspecified の省略、フォント 11.0 → 11。期待値でこの差のみ調整した normalized.rs で一致。原本ハッシュ不変。原本の XSD は #169 を再利用、保存版・外部版も合格。
- cargo fmt -p flow_domain -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、違反例32件。cargo build --locked -p flow_app --bin flow_app 成功。cargo test --locked -p flow_review -p flow_storage -p flow_view --lib --no-fail-fast -- exclusive_marker plane_order parallel_and_exclusive inclusive_gateway gateway_direction subprocess_visibility boolean_attributes 合格、比較3、保存13、画面1の計17件。以前の false の保護例は正例の再保存へ移し、不正値と排他以外への偽指定も負例に追加した。低優先度、オフライン、1ジョブ・1スレッド。
- D の preview.png で1280×720、空の菱形2か所を確認。680×420の preview-compact.png は50%で選択中の分岐名が菱形に重なり、合流名が線に近い。標準サイズでの配置は正常。#161 で確認した Claude /design 週間上限のため既存の描画と規格に従った。表示の切り替え UI は含まない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/170-marker に保持し、統合・必要反映後に整理する。
