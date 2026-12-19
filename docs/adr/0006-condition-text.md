# ADR 0006 — 読取結果に順序フローの根拠を保持する

受理 2026-12-19。Issue #9。FR-003 / 004 / 006、ARC-001 / 002 / 008、RS-001 / 003 / 005。

## 決定

InputPair::validate_bpmn を InputPair::parse_bpmn に置換して、両側の検証後だけ ParsedPair を返す。
flow_storage から flow_domain の不変値に変換する。ID の最小制約は ElementId に集める。
Process は省略可能な所属 ID、definitions の expressionLanguage と文書順の SequenceFlow を持つ。
Flow の conditionExpression は単一の直接の子だけを認め、文字参照を解決したテキストと CDATA を順に連結する。
空白を保持し、式の欠落と空本文を既存の Condition に投影する。明示 language と definitions の指定は別々に保持する。

## 強制と限界

正例と反例で検証する。式評価、言語の推定、単位変換は行わない。未対応の子要素を式から黙って捨てない。
別の XML パスでの再解析と、既定言語を各フローに複製する方式は、検証の重複とメモリ増加のため却下した。
この段階では照合と完全一致の判定は行わない。
