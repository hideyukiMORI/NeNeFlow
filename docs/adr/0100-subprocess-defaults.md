# ADR 0100　通常サブプロセスの明示的な既定属性を保持する

受理　2026-12-21　#173　ED-059

[MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) の subProcess には活動共通の3属性と triggeredByEvent がある。FlowNode のタスク用の既定値保持を活動共通に拡張し、通常サブプロセスでは明示された起動指定の false も記録する。真偽値の 0 は既存の型別正規化で扱う。未対応の値は再出力照合で保護する。受信タスクの instantiate と混同しない。イベント起動や補償は扱わない。
