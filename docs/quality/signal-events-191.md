# #191　シグナルイベント5種と同一文書の signalRef を往復する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/191)・[ADR 0118](../adr/0118-signal-events.md)

ED-077、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) でシグナル7件（開始1・境界2・中間受信1・中間送出2・終了1）を検出。未対応モデル要素34→27。未対応図要素6、ReadOnly、再開と保存拒否を維持。#189・#190 のエスカレーション図2件も Import、再開・書出しと復元成功。入力不変。

- flow_domain の工程・文書定義と参照整合、flow_storage の QName と読書き、flow_edit の予約 ID、flow_review の参照変更、flow_view の編集・比較・印刷と12言語の種別名を変更。参照 ID はシグナル・エスカレーション・メッセージで共通の格納欄を使い、別種から取得できない。[OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF) §10.5、§10.6 のイベントベースゲートウェイの規定に従いシグナルとメッセージは共存可能。受信タスクとメッセージ受信イベントの併用禁止は維持。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回は message_direction に開始・終了の分岐漏れ、次に比較文の複雑度11、ツール記号が61行。分岐を明示し、参照の記述を共通化、線分の作成と描画を分けて成功。テスト追加後の fmt・Clippy・規約検査、cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- escalation_ intermediate_ message_event boundary_ terminate_end every_language pool_ event_gateway signal_ message_refs message_task message_flow receive_task。66件と違反例32件成功。従来拒否した無参照の中間・境界シグナルは同じ入力を正例に移し、未対応の補償イベントを負例に追加。二重定義、外部・別種・欠落参照、編集・比較、ゲートウェイ、印刷を検査。低優先度・オフライン・1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/signal.bpmn)で DocumentFile の Import（8工程6経路）→保存→Native、編集再開、bpmn-moddle で38 ID・14図形と線、定義2件の位置と参照5件、名前、取付先を検査。再出力も警告なし、Import・モデル一致。3ファイル XSD 成功。[109%の実画面](../design/Signal-191.png)で三角形と輪郭を確認。40%は境界を選択できるがタスク名2行目の一部と円が重なる。別途対応。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/191-signals に保持し、統合・必要反映後に整理する。
