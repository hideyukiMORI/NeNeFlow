# ADR 0190　文書内の型定義を各データ要素から参照する

受理　2026-12-23　[#410](https://github.com/hideyukiMORI/NeNeFlow/issues/410)　ED-138　親 #361

[OMG BPMN 2.0.2 表8.47](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=120) と [第10章の ItemAwareElement](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=233) に従い、itemDefinition を RootDefinition に含める。itemKind と isCollection は省略を保持し、比較時は Information と false を既定値とする。型の ID を文書の採番対象に含め、宣言順を維持する。

データオブジェクト、ストア、それぞれの参照、入出力項目、タスク内プロパティに itemSubjectRef の指定を直接保持する。参照先からの転記はしない。既存の QName 解決で同一文書を識別し、プロセスより後の宣言も含めて型を検査する。データオブジェクトと入出力項目は型があれば集合指定の実効値を一致させる。既存の編集で不一致を生じさせない。未解決・別種・別名前空間・未対応の structureRef を編集可能としない。外部の型を読み込みに行かない。

[ADR 0163](0163-data-collection.md) の保存対象を広げる。[ADR 0173](0173-data-authoring.md) の一括削除では、型を明示したオブジェクト定義を独自の状態を持つ定義と同様に残す。型と割当の比較は既存の定義、データ、入出力仕様、プロパティの変更に含める。型には独自の図形や印刷記号を追加しない。
