# #146　図面名・説明・解像度の保持

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/146)・[ADR 0073](../adr/0073-diagram-attributes.md)

ED-032、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 事前調査・確認

- [align-elements.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/align-elements.bpmn) の図面属性を確認。この公開例は内部プロセスが2件で範囲外。[単一プロセスの公開例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/LabelBoundsSpec.simple.bpmn) のコピーの BPMNDiagram 開始タグを前者のものに置き換えた。D の public.bpmn はこの組合せ。DI.xsd の name、documentation は string、resolution は double。#145 ライブラリでこの組合せを開くと ReadOnly(Attribute)、XSD 成功。
- flow_domain の DiagramInfo と Process、flow_storage の ReferenceIndex と Output が属性を保持。名称と説明は XML の文字参照を含めて保持し、解像度は有限・正の値で指数表記も保持。工程・プロセス・画面倍率を変更しない。未知の属性、複数の図面、NaN、ゼロや負数は保護。スキーマ変更なし。
- 低優先度・オフライン・1ジョブ・試験1スレッド。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py、規約負例32件、cargo test --locked -p flow_storage --lib -- diagram_attributes document_attributes external_inspection v1_fixture manual_task_keeps の9件、cargo build --locked -p flow_app --bin flow_app が成功。自作の手作業図で改名・再読込、空文字・省略、異常入力、旧版を確認。
- D の attributes.rs・attributes.mjs で組合せ試料を Import → 別名保存 → Native → bpmn-moddle 10 読込・再保存・再読込（警告なし、10 ID・平面3要素）→ Import。Untitled Diagram、空の説明、96.00000267028808、モデル一致と原本ハッシュ不変。XSD は3段階とも成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/146-diagram に保持し、統合・必要反映後に整理する。
