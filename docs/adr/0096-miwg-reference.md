# ADR 0096　BPSim の宣言だけを持つ参照図を区別する

受理　2026-12-21　#169　ED-055

[MIWG A.1.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.1.0.bpmn) は BPSim の名前空間を宣言するが拡張内容を持たない。ADR 0031 の原本保持と出力照合を維持し、definitions にある接頭辞 bpsim と URI http://www.bpsim.org/schemas/1.0 の組を記録して同じ宣言を出力する。宣言のない図には付けない。

入れ子での追加や再束縛、他の接頭辞、拡張要素・属性は許可しない。標準属性の参照先や式の範囲の検査を維持する。外部データを読みに行かない。BPSim のモデルとシミュレーションは扱わない。
