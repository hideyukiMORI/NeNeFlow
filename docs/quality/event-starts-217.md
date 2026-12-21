# #217　外部イベントサブプロセスの起動条件を拡張

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/217)・[ADR 0142](../adr/0142-event-starts.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-091、ED-004〜008、FR-018、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。保存スキーマ変更なし。

## 確認範囲

#215 のメッセージ開始に加え、タイマー、条件、シグナルを単一開始点として受け付ける。flow_domain の種別判定を保存制約と flow_view の折畳み記号で共有。flow_storage の試験で未解決の参照、条件欠落、タイマー式の併記、開始定義の競合を保護。白紙からの新規配置や実行、全トリガーの受入は未達。

D:/NeNeFlow/outputs/217-event-starts/ に before.rs、verify.rs、verify.mjs、再保存結果と描画試料。#216 の非割込の外部形式から開始定義を置き換えた試験入力を使用。

- 日時・期間・周期・条件・シグナルの5例が ReadOnly(EditRules) から Import へ。原本保護、編集再開、名称変更、別名作成、再読込のモデル一致を確認。
- 展開・折畳みの計10件を bpmn-moddle で検査し、警告なし。タイマー本文、在庫条件の本文・式 ID・言語、シグナル Dispatch への参照、割込指定と親を照合。外部再保存後は10件とも Import、差分0、再出力可。入力5、Flow 保存10、外部再保存10が BPMN20.xsd に合格。
- 10件の印刷用 SVG で枠と割込表示を照合。期間・条件・シグナルで6画面を出力。40%の折畳み時に時計・罫線のある紙・三角と破線円、展開記号を確認。実機印刷は未確認。

## 検証

以下を低優先度・1ジョブで通過。関連26件、規約検査の負例32件。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_review
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --lib --no-fail-fast -- event_subprocess subprocess_trigger signal_event timer_event conditional_event message_start
cargo build --locked -p flow_app --bin flow_app
```
