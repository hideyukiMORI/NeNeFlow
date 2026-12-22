# ADR 0074　標準の真偽値は入力境界で表記をそろえる

受理　2026-12-21　#147　ED-033

#147 では [XML Schema Part 2 §3.2.2](https://www.w3.org/TR/xmlschema-2/#boolean) と BPMN の XSD に従う。対象は process の isClosed・isExecutable、タスクの isForCompensation、BPMNShape の isHorizontal・isExpanded・isMarkerVisible、Font の既存4属性のみ。XML の空白を除いた 0・1 と false・true の同値性を、モデル構築と外部照合が共有する属性処理で解決する。未対応の値・拡張に対する保存制約は維持する。出力は従来の true・false の表記。依存・保存形式は変えない。
