# #165　返信または時間を待つイベントベース分岐

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/165)・[ADR 0092](../adr/0092-event-gateway.md)

ED-051、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と変更

[OMG BPMN 2.0.2 §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=326) の分岐数と待機先への流入制約を確認。[リンクイベント例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/features/rules/link-event.bpmn) と #148 の29はリンク定義の必須 name を欠くため先に待機分岐を選択した。

flow_domain の NodeKind と Process で分岐先と本数を確認。flow_storage の XML 境界から読取・出力し、条件、未対応の起動属性や種別を保護。flow_edit は配置を制限。flow_review で排他・並列との差を要確認にし、flow_view は12言語の種類名、二重円と五角形の座標を画面・印刷に使用。

![返信または期限を待つ](../design/EventGateway-165.png)

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。画面の node が62行で初回 Clippy 不合格。菱形の描画を分離して合格、違反例32件。cargo build --locked -p flow_app --bin flow_app 成功。
- D の set.rs で [1分岐の例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/event-based-gateway.bpmn) は2要素1線で ReadOnly(EditRules)、[シグナル等を含む例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.eventBasedGatewayBasic.bpmn) は9要素で ReadOnly(Diagram)。ともに保存拒否、原本不変。
- fixtures/event-gateway.bpmn を trial.rs で Import → 別名保存 → Native で再開。bpmn-moddle で28 ID、図上11件、分岐先と P1D を確認し、再出力後の再取込が同一モデル。警告なし、原本ハッシュ不変、3段階とも XSD 合格。
- Direct2D で1280×720と680×420を確認。縮小時も選択した分岐と種類名、2本の行き先を視認。#161 の Claude /design 週間上限が継続中のため既存の描画系と規格を使用。
- コード確認で終点のみ変更時の検証漏れを発見し、分岐先の再検査を追加。XML や表示に変更なし。上記の静的検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- event_gateway gateway_direction intermediate_ timer_event parallel_tool_hits parallel_and_exclusive 合格。編集1、比較3、保存13、表示5の計22件。分岐や待機先の削除、追加の流入、終点変更、条件付き、1本、未対応属性を検証。低優先度、オフライン、1ジョブ・1スレッド。

新規配置、明示した instantiate や eventGatewayType、受信タスク、並列起動、実行は範囲外。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/165-gateway に保持し、統合・必要反映後に整理する。
