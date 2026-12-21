# ADR 0109　反復の XML 指定と表示記号を分けて保持する

受理　2026-12-21　#182　ED-068

[OMG BPMN 2.0.2 図10.46〜49](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=219) を参照。Activity の直下で standardLoopCharacteristics と multiInstanceLoopCharacteristics を認識する。ID と testBefore または isSequential の明示・省略を保持し、標準反復・逐次・並列を区別する。画面と印刷で記号の形を共有し、折りたたみ記号があれば併記する。

外部入力の構造照合・再解析を維持し、条件式や追加属性などを再現できない場合は読み取りに限定する。ループ実行と設定の変更は提供しない。
