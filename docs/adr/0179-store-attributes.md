# ADR 0179　ストア宣言の容量、無制限指定、状態を分けて保持する

受理　2026-12-23　[#388](https://github.com/hideyukiMORI/NeNeFlow/issues/388)　ED-127　親 #361

[OMG BPMN 2.0.2 の DataStore 属性表](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=238) は isUnlimited の既定を false、[規格の XML Schema](https://www.omg.org/spec/BPMN/2.0.2/) の Semantic.xsd は tDataStore で true とする。Flow は省略を値に変換しない。明示 true の場合は容量制限が適用されないが、capacity の指定は消さず別々に表示・比較・編集する。実行時の上限は判定しない。

[ADR 0090](0090-data-store-refs.md) の宣言が StoreAttributes を所有する。容量は xsd:integer として符号、ASCII 数字と両端の XML 空白を検証し、余分な符号・先頭の零を除いた十進文字列で保持する。機械整数の範囲で切り詰めない。真偽値の 1 と 0 も許す。属性を省略した従来の出力は変えない。

[ADR 0171](0171-data-state.md) の DataState を宣言直下に最大一つ許す。状態名を変えても状態 ID は変えず、[ADR 0178](0178-store-management.md) の宣言編集制約を適用。宣言の変更を共通定義として比較し、参照の状態、画面と印刷のラベルは変えない。未対応の型参照や不正な値は編集用に取り込まない。依存関係と XSD に変更なし。
