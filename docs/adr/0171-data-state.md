# ADR 0171　定義と各参照の状態を個別に保持する

受理　2026-12-23　[#372](https://github.com/hideyukiMORI/NeNeFlow/issues/372)　ED-119　親 #361

Semantic.xsd の tDataObject、tDataObjectReference、tDataStoreReference は各々が直接 dataState を最大一つ所有する。プロセス直下の各 DataItem に [ADR 0169](0169-io-state.md) の DataState を持たせる。集合の判定は定義を参照するが、状態は共有も補完もしない。ストア定義自体は今回の対象外。

読込時は所有要素の終了まで保留し、子の重複や解釈できない内容があれば保存可能な項目として確定しない。状態 ID は文書全体の ID 照合に含める。保存時は状態なしと空要素を区別し、同じ種類と ID のデータで状態の有無、ID、名称の変化を配置と分けて比較する。
