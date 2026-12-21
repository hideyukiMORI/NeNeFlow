# ADR 0120　エラーの送出を終了、受信を割り込み境界として区別する

受理　2026-12-21　#193　ED-079

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) と [OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF) 表8.41・§10.5 を参照。非実行の図でエラー定義・参照とその省略を扱い、稲妻の塗りと外周を受信・送出で区別する。境界エラーは常に割り込みなので cancelActivity=false を編集対象から除く。

文書内参照は既存の QName 処理、定義列、工程の参照欄と ID 予約に合流させる。別種、未解決、未対応属性・子要素を保護。実行やイベントサブプロセス、新規パレットは対象外。
