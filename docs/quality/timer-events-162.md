# #162　開始と中間受信のタイマー式を取り込む

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/162)・[ADR 0089](../adr/0089-timer-events.md)

ED-048、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

[OMG BPMN 2.0.2 §10.5](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=303) と bpmn-js [形式指定のある例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/event-subprocess-icons.bpmn)・[型省略例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/features/replace/01_replace.bpmn) を調査。flow_domain の TimerKind と TimerExpression に日時、期間、周期のいずれかと型・ID・言語・本文を保持。外部の式を評価しない。flow_storage で定義と式の階層を検証し、複数・未知の型・属性・再現できない名前空間を保護。flow_edit で新規配置を制限。flow_review は式の差を要確認にし、flow_view は12言語の種類名、画面と印刷で共通の目盛りと針を使用する。

![開始と中間のタイマー](../design/Timers-162.png)

## 検証記録

- cargo build --locked -p flow_app --bin flow_app。fixtures/timers.bpmn と日時・言語指定の派生図を D の trial.rs、date.rs で開き、保存と Native 再開。bpmn-moddle で周期、期間、日時の本文、型、言語、参照先を検証し再出力。各28 ID、図上11件。警告なし、再取込モデル一致、原本のハッシュ不変。2図の各3段階、計6件が XSD 合格。
- set.rs で #148 の24と #157 の混在イベント例を確認。前者は3工程、後者は5工程3線で読み取り専用。境界イベント等を含むため保存拒否。後者の未対応モデル件数は4から3に減少。
- cargo test --locked -p flow_review -p flow_storage -p flow_view --lib --no-fail-fast -- timer_event intermediate_ terminate_end message_event qualified_expression preserve_condition 合格。23件（比較4、保存14、画面5）。30分と60分を比較、CDATA、定義なしと空の本文の区別、匿名定義、重複式、異なる型・属性・配置の保護を確認。#157 の未対応例の空タイマーは今回の対応に伴い取込と再開の試験に移し、未対応のシグナルで保存拒否を検証。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格、違反例32件。比較関数の行数超過は要確認の説明を分けて修正。オフライン、低優先度1ジョブ、試験1スレッド。
- Direct2D 実画面で1280×720、680×420を確認。40%では針が小さく、選択して中間タイマーの種類名を確認。#161 の Claude /design 週間上限を踏まえ、既存記号の実装を使用。タイマー時刻の実行・妥当性評価、境界イベントは含まない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/162-timers に保持し、統合・必要反映後に整理する。
