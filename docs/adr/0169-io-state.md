# ADR 0169　入出力の状態を各項目に保持する

受理　2026-12-23　[#368](https://github.com/hideyukiMORI/NeNeFlow/issues/368)　ED-117　親 #361

[OMG BPMN 2.0.2 第10章](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=242) と Semantic.xsd の tDataInput、tDataOutput、tDataState に従う。ADR 0166〜0168 の項目が直接所有する状態を最大一つ保持する。状態が存在しない場合、空の状態、ID や名称を持つ状態を区別する。状態の ID は文書の識別子の照合に含める。

所属項目は既存の入出力仕様の読込順から確定し、集合の子や状態の子は許可しない。改名後の保存と比較を同じ項目から行う。状態の推定や遷移の評価、図にないラベルの追加は行わない。
