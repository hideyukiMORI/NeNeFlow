# ADR 0131　境界イベントの業務比較に既定値を適用する

受理　2026-12-21　#205　FR-003〜007、ED-060 / 062

Flow で別名保存した MIWG A.3.0 を bpmn-moddle で再保存すると、実際に割り込みを変更していなくても2件が対応確認待ちになった。[OMG BPMN 2.0.2 のスキーマ](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=311) と Semantic.xsd の tBoundaryEvent と tCatchEvent に従い、cancelActivity の省略は true、parallelMultiple の省略は false として比較する。取付先の変更とイベント自体の有無も照合する。

ADR 0101 の明示と省略を区別する保存、モデルの厳密な等価性、編集制限は維持する。flow_domain の Attachment が実効値を決め、描画・編集制約・変更表で共有する。変更の判定と理由の表示は同じ比較を用いる。式は評価しない。
