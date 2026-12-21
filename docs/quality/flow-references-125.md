# #125　外部図の入出力参照を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/125)・[ADR 0052](../adr/0052-flow-references.md)

ED-011、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と変更

事前に未完了課題の重複を確認。GitHub 連携が403のため gh issue create で #125〜127 を登録。origin/main を照合して専用枝を切り、#124 の 6e70dfc までを取り込んだ。開始時 CPU 11%。低優先度、オフライン、1ジョブ・試験1スレッドで実行した。

flow_storage の XML 境界で工程直下の incoming / outgoing を収集。flow_domain の Process は明示された方向の列を保持し、接続変更で再構成する。排他の outgoing は既存の Gateway を使用。初回パッチのテスト文脈不一致は実ファイル照合後に再適用。未対応属性は読取専用。参照の過不足は方向ごとの診断で、位置は最後に読んだ参照の位置。複雑な名前空間付き参照は未対応。

## 検証

- cargo test --locked -p flow_storage --lib -- parallel_explicit typed_tasks_round_trip v1_fixture_stays_readable purchase_round_trips invalid_outgoing の4件と、同じコマンド末尾のフィルターを explicit_links parallel_explicit にした4件が成功。重複を除き7件。並列の従来の読取専用例は取込と往復を要求する試験に変更。向き、重複、欠落、不明参照、子要素、旧図、明示順、再接続、削除、再追加を検査。
- python -B eng/conformance.py は初回 RS-016。初期化を明示。Clippy は新規試験の複雑度12を検出し、入力照合を分離。cargo fmt -p flow_domain -p flow_storage と対象試験の再実行、cargo clippy --locked -p flow_storage -p flow_domain --no-deps --tests -- -D warnings、規約検査（negative proofs 32件）、cargo build --locked -p flow_app --bin flow_app が成功。
- [出荷図](../../crates/flow_storage/fixtures/explicit-shipping.bpmn)は線の文書順と異なる順に参照する。Windows 125%で試験プロセスに UI Automation とキー相当のメッセージを使い、7工程7経路を開き Gateway_1 を「同時に確認」に改名。別名保存し、原本のハッシュ不変と、名前空間・改名以外の全文一致を確認。[既存のXSD](parallel-123.md#xml-schema-との照合)で保存前後の2件が成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/125-external に保持し、統合・必要反映後に整理する。
