# ADR 0121　条件イベントとタイマーの式を共通の型で保持する

受理　2026-12-21　#194　ED-080

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) には空の condition を伴う開始・中間受信・境界2種がある。[OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF) §10.5 と tConditionalEventDefinition に従い condition が1個必要。式の有無を文字列が空かどうかと区別し、タイマー専用の式型と XML 経路をイベント式へ一般化する。順序フローの分岐条件とは所有者と制約が異なる。

ID・言語・宣言型・本文を保持。条件は実行・評価せず、式の変化は比較で報告。未対応の型や子要素、誤った定義・重複・欠落は保護。中間受信をイベントベースゲートウェイの待機対象に含め、三種を罫線入りの紙で表示。
