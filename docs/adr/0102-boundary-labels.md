# ADR 0102　境界イベントの表示位置と折りたたみの記号を保護する

受理　2026-12-21　#175　ED-061

[MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) の縮小時、イベント名を外側にずらすだけでは隣の工程を隠す。既存の経路ラベルの空き位置探索と DirectWrite の計測を使い、クリック領域と表示位置を一致させる。折りたたんだサブプロセスは下端の開閉記号の領域を除いて名称を配置する。保存する DI 座標は変更しない。
