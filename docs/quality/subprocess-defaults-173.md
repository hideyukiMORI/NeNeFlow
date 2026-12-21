# #173　サブプロセスの既定属性を保持

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/173)・[ADR 0100](../adr/0100-subprocess-defaults.md)

ED-059、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 保存する範囲

flow_domain の NodeKind::is_activity でタスクとサブプロセスを識別。FlowNode の activity_defaults で3属性の明記を保持し、サブプロセスの triggeredByEvent の明記を別に持つ。flow_storage の属性正規化・取り付け先判定・保存を共通化。既定外の数量、補償、イベント起動、他の工程の起動指定は保護する。

## 検証

- cargo fmt -p flow_domain -p flow_storage、cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings。初回はテストの format! が未解決。alloc::format! に直して成功。python -B eng/conformance.py（違反例32件）合格。cargo test --locked -p flow_storage --lib --no-fail-fast -- subprocess_ subplane boolean_attributes document_attributes diagram_attributes boundary_event message_task の22件合格。cargo build --locked -p flow_app --bin flow_app 成功。低優先度、オフライン、1ジョブ・1スレッド。
- subprocess.bpmn の D コピーに4属性を追加。trial.rs で Import → 別名保存 → Native 再開一致。Flow は数値の偽を false で書き戻し、4属性を保持。bpmn-moddle で27 ID、図上12件、内訳7件と各値を検査。警告なし。外部再出力は既定の4属性を省略するため明記の有無を含む比較では差があり、元の属性なしのモデルと完全一致。再取込は Import、試験入力不変、3ファイル XSD 合格。
- MIWG A.3.0 自体の境界イベントの編集は後続。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/173-subprocess に保持し、統合・必要反映後に整理する。
