# #190　中間送出・終了のエスカレーションを外部図と往復する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/190)・[ADR 0117](../adr/0117-escalation-throw.md)

ED-076、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) は境界2・中間送出1・終了1の計4件を区別。未対応モデル数36→34。未対応の図要素6のため ReadOnly 維持。bpmn-js case52 も引き続き参照を解決し ReadOnly。両図で編集再開・保存を拒否し元ファイル不変。

- flow_domain の送出・終了判定と flow_storage の読書き、flow_edit の新規発行制限、flow_review の報告、flow_view の実描画・比較・印刷、選択時の12言語の種別名を変更。[OMG BPMN 2.0.2 §10.5](https://www.omg.org/spec/BPMN/2.0.2/PDF) の送出と受信の区別に従い、同じ輪郭で塗り分ける。
- [自作図](../../crates/flow_storage/fixtures/escalation.bpmn) は中間送出と終了で定義を共有。DocumentFile の Import（6工程5経路）→保存→Native、編集再開、bpmn-moddle で定義の実体・種別・コード・29 ID・11図形と線を照合、再出力後の Import で全モデル一致。警告なし。3ファイル XSD 合格。入力不変。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。初回 node が61行で上限超過。プール描画を分離し再検査と cargo build --locked -p flow_app --bin flow_app に成功。D の実描画で公開図 case20 は #188 と画素一致。自作図109%で矢じり・外周を確認。40%の種別名末尾が欠けたため、幅を測って収まらない場合は見出しの下に置き、さらに長い場合は既存の省略表示。修正後の[日本語](../design/Escalation-190.png)・英語とも680×420で末尾と ID が読める。他10言語は文言設定まで。Claude /design は #182 で週間上限。
- 追加検査で呼出行末の記号漏れ、試験の複雑度13を検出。記号を修正、参照省略時の試験を分離して fmt・Clippy・規約検査を通過。cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- escalation_ intermediate_ message_event boundary_ terminate_end every_language pool_ event_gateway。50件と規約違反例32件成功。正常・異常の読込、改名・再保存、接続方向、印刷の塗り・外周を確認。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/190-throw に保持し、統合・必要反映後に整理する。
