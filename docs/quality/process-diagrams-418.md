# 独立した図を持つプロセス呼出の保存と比較

2026-12-23　[#418](https://github.com/hideyukiMORI/NeNeFlow/issues/418)　親 #361、作図 #414。[ADR 0193](../adr/0193-process-diagrams.md) と [架空の観測図](../../crates/flow_storage/fixtures/process-pages.bpmn)。

PM-001・002、ED-064・067・070・109・141、ARC-001・002・008・010、QLT-001・012・013、GIT-001〜004。例外なし。依存・スキーマの変更なし。

## 動作と制限

- flow_domain の Process は先頭図に文書共通の定義を持たせ、別プロセスの図を宣言順に保持する。新しい ID は全図から採番し、折りたたんだ呼出の参照先をプロセス、共通タスク、共通ユーザータスクに区別する。
- flow_storage は二つ目のプロセスを検出した時に限り、後続の協調宣言と図数を既存の読取制限下で確認する。協調図は従来の索引を使う。独立図では工程、線、図形などを図ごとに解決し、呼出と ID 重複を文書全体で検査する。保存時は全図を再解析して一致を確認する。
- flow_review は先頭プロセスとプロセス集合が一致する文書の全図を ID で照合する。呼出先だけの改名を検出し、工程の所属替えは拒否する。図の増減は比較を保留する。文書全体の同一性は判定しない。
- 独立図ではプロセス宣言と同じ順に一つずつ図が必要。協調図やサブプロセスの別平面との混在、自己呼出、展開した呼出は編集対象外。既存の協調図で内訳を省略した呼出は引き続き閲覧のみ。後続図から文書共通の定義を使う場合、呼出以外の参照の一部も保護対象になる。
- 今回の範囲は保存・再開・比較。白紙からの新規作図、割当、呼出先への移動・戻りと印刷は #414 で確認する。実行機能は含まない。

## 試行と結果

1. 初回は比較テスト用の未使用 import でビルドを停止。比較テストを追加し、Clippy が複雑度 12 を検出した試験を呼出元と呼出先に分割した。cargo fmt 後、`cargo clippy -p flow_domain -p flow_storage -p flow_review --locked --all-targets -- -D warnings` と `python -B eng/conformance.py` 成功。負例32件。
2. `cargo test --locked -p flow_storage -- process_pages global_calls collaboration process_count` は17件成功。前方・後方参照、明示・省略した折りたたみ、両種の共通タスク、欠けた図、未解決、重複、所属の違う図形・順序フロー、2図目だけの差分を確認した。
3. `cargo build --locked -p flow_edit -p flow_storage` 後、D ドライブの作業領域で Rust の DocumentFile と EditSession を使用。2図目の工程 ID を Task_4 にした外部図を開き、先頭図に Task_5 を追加。取消・再実行と別名保存・再開の一致、原本バイト不変を確認。台帳へ登録し、変更を現行版にして旧版を下書きに復元。バックアップから別台帳に戻し、現行版、下書き、再読込とファイル全体のバイト一致を確認した。
4. bpmn-moddle で保存図の2平面、3種の呼出、2図目の経路と端点を照合して再出力。警告0件。Flow の再取込で比較差分0件、追編集後も2図。外部入力、Flow 出力、再出力の3件が .NET XmlSchemaSet による BPMN20.xsd 検査に合格した。
5. 読取専用を後続図にも適用し、独立図へのプール配置を防止した。対象 Clippy と規約検査、`cargo test --locked -p flow_storage -- process_pages call_activity` は成功、8件。前の試験と重複あり。必須検査と CI は PR に記録する。
