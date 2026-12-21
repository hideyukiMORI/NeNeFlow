# ADR 0062　明示された方向と標準タスクの既定値を往復する

受理　2026-12-21　#135　ED-021

[OMG BPMN 2.0.2 §10.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=319) と Semantic.xsd を参照。排他・並列ゲートウェイで明示した方向は順序フローの入出次数で検証する。双方が複数なら Mixed、出側だけ複数なら Diverging、入側だけ複数なら Converging。それ以外は Unspecified。矛盾する入力を保存せず、接続変更後は具体的に指定されていた方向のみを更新する。明示 Unspecified や省略には新たな意味を付けない。メッセージは数えない。

タスクの startQuantity と completionQuantity は明示された 1、isForCompensation は明示 false、definitions の typeLanguage は XML Schema の URI に限定する。標準の既定値の有無を保持し、未知値・別の値・余分な属性は保護する。実行・補償やスキーマの解決は行わない。
