# #137　外部図のプレーンテキストの説明文

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/137)・[ADR 0064](../adr/0064-documentation.md)

ED-023、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と実装

- Semantic.xsd の tDocumentation と tBaseElement を確認。開始時 CPU 5%。[購買例](../../crates/flow_storage/fixtures/documented-purchase.bpmn)を作成。プロセス、工程、順序フローに説明を ID ごとに順序付きで保持。採番時は説明の ID も予約する。所有者を削除したら付随する説明だけを除く。画面の編集対象、比較結果、業務手順書には追加しない。XML スキーマ、依存変更なし。対応表は #132、#136 完了分の記述も更新。
- 追加要素、HTML 等の未対応書式、独自属性やコメントのある場合は保護する。改行や空白を含む文字列をデータとして扱い、式と分けて保存する。参加者、レーン、メッセージの説明は未対応。

## 試験

- 低優先度、オフライン、1並列。`cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py`、`cargo build --locked -p flow_app --bin flow_app`、`cargo test --locked -p flow_storage --lib -- documentation_ qualified_expression preserve_condition ambiguous_condition splitting_text model_order_restores message_round_trip v1_fixture participant_preserves explicit_links_keep unsupported_external_details` 14件成功。試験追加後の flow_storage fmt、Clippy、規約検査（負例32）成功。
- ID 重複、複数・空文、前後の空白、改行、CDATA、特殊文字、改名、移動、削除、親子の区別、未対応の内容、従来の条件式・明示順・旧版を確認。
- D の notes.rs と notes.mjs で DocumentFile Import → 別名保存 Native は完全一致。bpmn-moddle 10 は20 ID、7図形・経路、説明の順、空の説明の ID、条件本文を確認し警告なし。外部再出力は Import 可、初回の厳密比較は不一致。外部側が textFormat の既定値 text/plain の明示を省略。expected.rs でこの1属性だけを差し引いた期待値とモデル全体の一致を確認。原本ハッシュ不変、XSD 3件合格。Windows の画面操作は未実施。
- 次の外部例を bpmn-js で検索し、矩形のない BPMNLabel を含む候補を確認。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/137-documentation に保持し、統合・必要反映後に整理する。
