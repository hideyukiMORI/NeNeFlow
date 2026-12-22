# #194　条件イベントの開始・中間受信・境界を条件式ごと往復する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/194)・[ADR 0121](../adr/0121-conditional-events.md)

ED-080、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) の開始・中間受信・境界2件と空の condition 4件を確認。未対応モデル要素25→17、未対応図要素6。ReadOnly、編集再開・保存拒否を維持。#189、#193 の図は Import、編集再開と保存復元に成功。元ファイル不変。

- [OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF) §10.5 と Semantic.xsd の tConditionalEventDefinition で condition 必須を確認。タイマー試験図は timer-events.bpmn でなく timers.bpmn。flow_domain の TimerExpression・TimerKind を EventExpression・EventExpressionKind へ一般化。flow_storage の XML 処理も共有。条件式の ID・型・言語・本文を評価せず保持。flow_edit の発行制限、flow_review の比較、flow_view の編集・比較・印刷と12言語の種別名を変更。分岐の conditionExpression は既存のまま。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回 pending_node の複雑度11、次に SVG と言語試験が61・63行。参照変更の共通化と関数分離で解消。D の初回試験は ReadOnly(Attribute)。外部 XML 照合で式の型・本文の扱いがタイマー等に限定されていたため、判定を共通化して condition を追加。flow_storage の fmt・Clippy・規約検査・アプリビルドを再実施。
- [自作図](../../crates/flow_storage/fixtures/conditional-events.bpmn) は DocumentFile で Import（8工程6経路）→保存→Native、編集再開成功。bpmn-moddle で38 ID・14図形と線、日本語の式と特殊文字・空の condition・言語・非割込を照合、警告なし。再出力後も Import・全モデル一致。3ファイル XSD 成功。[109%の実画面](../design/Conditional-194.png)と40%の選択で罫線記号と外周を確認。
- テスト追加後の fmt・Clippy・規約検査、cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- conditional_event timer_ condition_ qualified_expression event_gateway signal_event boundary_event signal_refs error_refs escalation_refs message_refs every_language。54件と違反例32件成功。欠落・重複・誤型・消える名前空間への依存・タイマー式との混同を保護。待機、改名・印刷・比較も検査。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/194-conditions に保持し、統合・必要反映後に整理する。
