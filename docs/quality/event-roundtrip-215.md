# #215　メッセージ開始のイベントサブプロセスの限定往復

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/215)・[ADR 0140](../adr/0140-event-roundtrip.md)・[受入表](process-modeling-206.md)・[入力例](../../crates/flow_storage/fixtures/event-subprocess.bpmn)

PM-001・002、ED-089、ED-004〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。

## 成果と制約

flow_domain の EventStarts で直接の開始点を集計し、flow_view の表示と編集制約で共有。追加・削除・接続・再接続・保存時に検査。flow_storage で制約を満たすイベント起動を出力。イベント枠がない場合は開始点集計を省く。BPMN の既存属性のみ使用。独自スキーマ変更なし。

D:/NeNeFlow/outputs/215-event-roundtrip/ に証跡を保存。通常の埋込の試験ファイルを元にメッセージ開始のイベントサブプロセスを作り、親の順序フローを枠の外へ迂回させた。#214 の実在の複合図は別の未対応内容を含み、今回の合格対象に含めない。

- before.rs で true と 1 が ReadOnly(Structure)、通常指定で Import。変更後は両方 Import。isInterrupting=false は ReadOnly(Attribute) を維持。
- verify.rs で原本の上書き拒否・元バイト一致、編集再開、名称変更、展開・折畳み、別名保存・再読込のモデル一致を確認。verify.mjs で bpmn-moddle により4件を読み、親、トリガー、名称、展開指定を照合。警告0件で再保存し Flow 再読込は全4件 Import、差分0、再出力可。入力2、出力4、外部再保存4を BPMN20.xsd で検証。
- event215-open.png と event215-fold.png で外部再保存後の89%と40%を確認。印刷用 HTML はどちらも点線枠1つ、展開時に子、折畳み時は開始記号と展開記号。実プリンタは未確認。
- 開始の欠落・複数・無指定、非対応トリガー、枠への接続、開始への逆流、削除などを試験。枠ごとの削除は可。実行や白紙からの新規作図は未対応。

## 試行と検証

最初の試験ビルドは編集エラーから保存エラーへの変換不足5箇所を Failure::Edit で修正。別試験プログラムの LNK1181 は既設 Windows ライブラリの検索先を指定。以下を低優先度・1ジョブで実施。関連28件、規約検査の負例32件。開始欠落例を追加し対象1件と flow_storage の Clippy も再確認。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_edit
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view -p flow_domain -p flow_storage -p flow_edit --lib --no-fail-fast -- subprocess event_subprocess connection_layout message_start boundary_event
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_storage --lib -- event_subprocess_protects_incomplete_or_unhandled_input
```
