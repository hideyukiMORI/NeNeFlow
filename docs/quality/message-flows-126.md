# #126　外部プールとメッセージフロー

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/126)・[ADR 0053](../adr/0053-message-flows.md)

ED-012、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応と検証

- #125 の上に実装。外部参加者の配置・選択・改名・接続・連動削除・履歴、レーンとの区別、既定の内部枠、協調の XML と DI、画面・比較・印刷の記号、12 言語の操作項目を更新。新しい依存・独自スキーマなし。[図と操作](../BPMN_COVERAGE.md)。
- GitHub 連携の書込 403 後、許可済みの #125〜127 を CLI で登録。Claude のバックグラウンド /design（Canvas での視覚共有）の相談は週間上限で回答なし。既存の作図部品と [BPMN §9](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=149) を使用。編集補助の構文エラーを適用前に修正。D 側で EditSession の白紙から送受信図を生成し保存・再読込一致。実描画の初回 1280×720 と 680×420 で白丸が半分隠れたため手前に移動。比較、印刷も描画順を修正。内部枠の ID を衝突回避のため変更。再描画で両サイズを確認。
- 低優先度・オフライン・1ジョブ。cargo test --locked -p flow_edit -p flow_storage -p flow_view --lib -- message_ parallel_tool lane_controls every_language_has_unique_metadata explicit_links bad_references print::tests で16件成功。XML 読込の複雑度 11/10、比較描画 65/60 行の指摘は関数分割。cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32）、cargo build --locked -p flow_app --bin flow_app が成功。分割後 storage の message_ purchase_files explicit_links bad_references 6件成功（重複除き計17件）。
- 実アプリ専用 PID、UI Automation、DPI 120。工程6・経路5の図を開き、次へ5回と F2 で「取引先」を「仕入先」に変更、別名保存。名称だけが変わり元のハッシュは不変。原本・別名版とも XmlSchemaSet による BPMN20.xsd 検証成功。実機の物理キー、Narrator、紙への出力は未確認。
- 内部参加者の独自 ID・位置、複数プロセス、メッセージの型情報等の自由な再編集は未対応。再現できない外部情報は読取専用または診断。比較は文書全体の同一性を保証しない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/126-messages に保持し、統合・必要反映後に整理する。
