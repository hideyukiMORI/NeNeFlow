# #181　同一文書のグローバルタスクを呼ぶ工程を編集・再保存する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/181)・[ADR 0108](../adr/0108-global-calls.md)

ED-067、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_domain の RootDefinition で共通タスク2種類を区別。Process の文書 ID・採番に含め、編集時は calledElement が一致する種類の宣言を指す場合だけ許可。flow_storage の reference_index で宣言の前後・名前を保持し、既存の Calls に登録。output が宣言と参照を書き戻す。既存の構造照合・再解析を使用。flow_edit に再開時の採番試験を追加。

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py と cargo build --locked -p flow_app --bin flow_app。試験追加後も fmt・Clippy・規約検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- call_activity global_calls message_refs data_store_refs group_ collaboration_review intermediate_event_ids subprocess_heading。25件、違反例32件合格。ローカル修飾参照、工程削除後の宣言、ID競合、種別不整合、未指定・プロセス呼出、未対応属性や子、分類・メッセージ・ストアを確認。オフライン、低優先度、1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/global-calls.bpmn)を実装の DocumentFile で取り込み、Confirm を (100,110) へ移動し「承認依頼」に改名。別名保存と再読込で Native。初回の外部試験は保存前の図形 ID ConfirmShape が残ると仮定し Node TypeError。Flow はこの ID を再生成するため、保存済みの同一ファイルで BPMNShape の bpmnElement から工程を特定した。
- bpmn-moddle 10 で宣言順・種類・名前（& を含む）・参照・改名・移動を確認。15 ID、図形と線5件。外部再保存の再解析で警告なし、Flow は Import で編集後モデルに完全一致。3ファイルの XSD 合格、元ファイルのハッシュ一致。D の corpus.exe でも3件を再開・メモリ保存・復元。[MIWG B.1.0 と B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) は引き続き読取専用で、再開と保存を拒否。5件の入力バイト不変。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/181-calls に保持し、統合・必要反映後に整理する。
