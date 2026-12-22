# #167　包含ゲートウェイの分岐と合流

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/167)・[ADR 0094](../adr/0094-inclusive-gateway.md)

ED-053、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 取込と表示

[OMG BPMN 2.0.2 §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=321) を確認。flow_domain で排他・包含を別の NodeKind とし、条件側の FlowSource を Branch に一般化。flow_storage は同じ既定経路・送出順の解決を通し、XML の種類と方向を保存する。flow_edit は配置を制限。flow_review は種類の差を要確認にし、条件経路の有無の報告で包含を排他と誤記しない。flow_view は12言語の種類名、画面・印刷で共通の円の比率を使用する。新規配置、条件評価、実行は含まない。

![通知手段の包含分岐と合流](../design/Inclusive-167.png)

## 公開図の前後比較

#166 の extra.txt と D の set.rs、report.txt を比較。4件の原本は不変、保存制限も確認。

- [既定経路の例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/popup-menu/ReplaceMenuProvider.defaultFlowsFromInclusiveGateways.bpmn) は InvalidSource から Import。3工程2線、14 ID、図上5件。既定は SequenceFlow_1、送出先は Task_1、Task_2。
- [ゲートウェイ一覧](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/gateways.bpmn) は ReadOnly(Diagram) のまま。認識工程が5から6へ増加し複合等は保護。
- [条件付きの例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/conditional-flow.bpmn) は InvalidTarget から ReadOnly(Attribute)。14工程16線。D の probe1〜7 で isImmediate・条件式 ID・型を組み合わせて外しても保護。XSD で必須 targetNamespace の欠落を確認。名前空間だけを補った ns0 は保護、追加で即時指定または条件式 ID の片方を外した ns1、ns2 も保護。両方を外した ns3、さらに型も外した ns7 は Import。原本の修復や無断補完は行わない。
- [拡張入りの例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/conditional-flow-default.bpmn) は InvalidTarget から ReadOnly(Extension)、7工程7線。

## 検証

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。初回はツールの描画関数が61行で失敗。菱形の描画を分けて合格。違反例32件。cargo build --locked -p flow_app --bin flow_app 成功。
- D の trial.rs で公開の既定経路例、example.rs で fixtures/inclusive.bpmn（33 ID、図上15件）を別名保存して Native 再開。bpmn-moddle で前者の参照、後者の合流・条件2つ・既定・宣言順と異なる送出順を確認し再出力。両方とも警告なし、モデル一致、原本不変。各3段階で XSD 計6件合格。
- Direct2D で1280×720、680×420の分岐と合流、既定表示を確認。縮小時は既定ラベルが線の上方に移る。#161 の Claude /design 週間上限を踏まえ既存描画系と仕様の記号を使用。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- gateway branch changing_the_default invalid_references_conditions parallel_and_exclusive model_order_preserves_xor condition_text 合格、編集6、比較3、保存15、画面4の計28件。既定経路と条件の衝突、送出順変更、重複、未対応属性、再接続、取り消し、記号を確認。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/167-inclusive に保持し、統合・必要反映後に整理する。
