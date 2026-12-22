# #136　同一文書の名前空間を指す参照

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/136)・[ADR 0063](../adr/0063-qualified-refs.md)

ED-022、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と実装

- BPMNDI.xsd と Semantic.xsd で QName と IDREF の違いを確認。開始時 CPU 9%。Windows の検索パスのワイルドカードは直接ファイル名へ変更。差分作成補助の構文エラーは適用前に修正。
- 同じ文書の targetNamespace に結び付いた接頭辞だけを解決する。要素ごとの名前空間を使い、属性の読込と外部照合で処理を共有。incoming / outgoing は分割された文字・CDATA を現行の長さ制限内で結合する。プロセス、メッセージ、図形と書式の QName を既存経路で参照確認する。sequenceFlow、レーン所属と既定経路の IDREF は変換しない。スキーマ・依存変更なし。
- 外部の URI は参照しない。対象名前空間が式の有効範囲に宣言され本文にコロンがある場合、意味が変わる可能性があるため読取専用とする。式の文法を解釈しないので文字列中のコロンも保護する。原文を保持するには元ファイルを使用する。

## 試験

- 低優先度、オフライン、1並列。`cargo fmt -p flow_storage;cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings;python -B eng/conformance.py` と `cargo build --locked -p flow_app --bin flow_app` 成功。`cargo test --locked -p flow_storage --lib -- qualified_ prefixes_do_not splitting_text bounded_structure preserve_condition ambiguous_condition gateway_roles invalid_gateway_references explicit_ unsupported_external_details external_inspection participant_protects message_round_trip label_style_protect v1_fixture` 22件成功。別文書、再束縛、未定義、二重接頭辞、未知属性や追加要素の保護、明示順、長さ制限、旧版バイト一致を含む。
- [出荷図](../../crates/flow_storage/fixtures/qualified-shipping.bpmn)を D の qualified.rs / mjs で DocumentFile Import → 別名保存 Native → bpmn-moddle 10 → Import。31 ID、14図形・経路。入出力参照、先頭図形、送出順の保持、再解析に警告なし、モデル一致、原本不変、XSD 3件成功。
- 追加の条件式保護後は `cargo test --locked -p flow_storage --lib -- qualified_expression unsupported_external_details external_inspection qualified_text_plane model_order_preserves` 5件、flow_storage の Clippy と規約検査（負例32）に合格。文書内参照の正規化のみで、接頭辞そのものの維持、他文書の解決、Windows 実機での新たな手操作は対象外。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/136-qualified に保持し、統合・必要反映後に整理する。
