# #210　活動の既定経路の取込・編集・比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/210)・[ADR 0135](../adr/0135-activity-defaults.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-086、FR-015、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。321d28f からの開発版。未統合。

## 実装と利用方法

[OMG BPMN 2.0.2 第10章の活動の属性](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=180) と [図8.34](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=126) を確認。タスク・サブプロセス・呼出活動から出る条件のない順序フローを選び、プロパティで「既定経路にする」。選択を変更すると前の指定が外れる。「既定経路を解除」で条件の設定に戻れる。

flow_domain に FlowSource::ActivityDefault を追加。flow_storage の参照解決を Gateway から OutgoingRules へ拡張し、活動の明示 outgoing とゲートウェイの順序を分離。flow_review は同じ起点での役割変更だけを既定差として扱う。flow_view の操作対象・線の表示と12言語のエラー案内を修正。既定線に条件式を重ねた外部図は式を削除せず読取専用に保つ。

## 実測

- [#208](sequence-markers-208.md) の活動に default を与えた例と別の起点を参照した反例は変更前どちらも ReadOnly(Attribute)。変更後は正例が Import、反例が InvalidDefault（5行目）。メッセージ・空参照・未定義も拒否。
- 通常、サービス、ユーザー、手作業、送信、受信、サブプロセスで設定・解除・再指定後のモデル、送出順、比較を確認。呼出例には最初に複数プロセスの calls.bpmn を使い、既存仕様の ReadOnly(Structure) を確認。global-calls.bpmn で編集可能な呼出も確認。
- タスク・呼出活動を Flow 保存 → bpmn-moddle 再保存 → Flow 再読込。警告なし、両方 Import、元と差分0、解除版との差分各1。書出・解除・外部再保存の計6ファイルが BPMN20.xsd に合格。Direct2D で1280×720・680×420の設定と解除を確認。印刷ではタスクの条件記号2個を維持し、斜線は設定時1個・解除時0個。縮小時に条件の要約が下の線に寄る場合が残る。
- 外部検証集の default を含む3件に限定して比較。元ファイルのバイト不変、自己比較0件、保存拒否を維持。複製で default を外して照合。未対応要素のため、これらの原本の編集・保存は未達。

| 入力 | 認識した既定の数（前→後） | 複製の差分 | 保護理由 |
| --- | --- | --- | --- |
| case12 | 0→1 | 1 | Structure |
| MIWG A.2.1 | 1→3 | 3 | Extension |
| MIWG B.2.0 | 2→2 | 2 | Diagram |

## 試験と履歴

D:/NeNeFlow/outputs/210-activity-defaults に before、back、verify.mjs、clear、roundtrip、default210 の入力と実測を保管。初回は参照解決関数が61行、次に試験の認知的複雑度が12。メッセージ線の判定を接続変換にまとめ、試験は検証関数に分けた。

低優先度・オフライン・1ジョブで cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain・flow_edit・flow_review・flow_storage・flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app が合格。cargo test --locked --lib は活動の正負2件、接続・取消・ゲートウェイ・比較・表示19件、呼出と多言語4件が合格。全体ゲートと実機プリンターは未実施。
