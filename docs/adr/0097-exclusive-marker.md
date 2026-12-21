# ADR 0097　排他ゲートウェイの記号の省略と非表示を区別する

受理　2026-12-21　#170　ED-056

[BPMN 2.0.2 の BPMNShape](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=403) と [MIWG A.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.2.0.bpmn) を照合。ADR 0031 の照合に従って isMarkerVisible を省略・真・偽のまま保存する。偽で空の菱形、真と省略で従来の × を表示する。排他の意味に変更はない。排他以外への指定、不正値は引き続き保護する。

編集画面、比較画面、印刷で同じ記号の判定を使う。表示状態の変化を配置差として扱い、比較文にも表示状態を記載する。記号の切り替え UI は追加しない。
