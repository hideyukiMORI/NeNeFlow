# #150　外部図のテキスト注釈と無向の関連

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/150)・[ADR 0077](../adr/0077-text-annotations.md)

ED-036、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[OMG BPMN 2.0.2 §8.3](https://www.omg.org/spec/BPMN/2.0.2/PDF) と [bpmn-js simple-cropping](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/draw/BpmnRenderer.simple-cropping.bpmn) の構造を確認した。前者の Association と Text Annotation を参照。#149 で閲覧できた図のうち対応部分を欠落なく保存できる組に限定。XML と図の順を独立に保持する。起点の移動時に最初の端点のみ引き直し、起点削除時は説明を残す。比較は注釈・関連のモデルと図形を対象外件数に含める。実行可能な入力は保護する。

- 低優先度・直列で cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_review、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。初回の Option 判定、終了処理の複雑さ11、描画初期化65行、試験の複雑さ12→11を、状態更新・点線生成の共有化・削除試験の分離で解消。
- `cargo test --locked -p flow_edit -p flow_storage -p flow_view --lib -- annotation_ association_review` 7件成功。試験の分割後に `cargo test --locked -p flow_storage -p flow_review -p flow_view --lib -- annotation_removed annotation_text_and plane_order qualified_text model_order_preserves identical_pair japanese_report_preserves preview_escapes message_preview no_empty_or_unpositioned` 12件成功。異なる試験は計18件。CDATA・空白のみ・空・省略と既定値明示、参照の修飾・方向・不整合・欠落、採番衝突、折れ点、削除と取消、印刷時のエスケープを検証した。
- 前回25件中、注釈・関連がある6例を対象に D の set.exe で検証。31 が Import に改善。19・29 は図、36 は実行可能属性、37 は拡張で引き続き読取専用。12 は入れ子で OutsideProcess。前回の他19件を合わせると編集可能11、読取専用11、停止3。05・06 のファイル名は先頭ゼロを補って実行属性を確認。15 は複数平面。次の18は ReadOnly(Diagram)。
- D の trial と cropping の検証用 Rust、Node で自作 annotated-shipping と公開31を DocumentFile::open → 別名作成 → Native → bpmn-moddle 再出力 → Import。工程と線、注釈、関連を含む Process が一致し、原本のハッシュ不変。35 ID・平面16件と24 ID・平面10件、警告なし。各3段階の XSD 合格。
- 指定の Claude /design に Canvas の説明を添え非表示で相談。週間上限で回答なし。[Direct2D 描画](../design/Annotations-150.png) と680×420を確認。初回36%では「蔵」のみ。既存の文字計測で文頭を残して「割れ物 &…」に修正。印刷 SVG の角括弧には線色を明示した。D の描画試験に印刷を追加した際の format! 解決失敗は std::format! で修正。生成 HTML に点線とエスケープした全文があることを検証。実紙印刷は未実施。
- 注釈自体の編集、リッチテキスト、有向線、データ関連は対象外。比較では個別差分を出さない。表示が省略されても本文自体を切り詰めない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/150-notes に保持し、統合・必要反映後に整理する。
