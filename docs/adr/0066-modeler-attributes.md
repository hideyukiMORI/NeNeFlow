# ADR 0066　Camunda Modeler の実行先メタデータを保持する

受理　2026-12-21　#139　ED-025

BPMN20.xsd の definitions は他の名前空間の属性を許す。Camunda Modeler の http://camunda.org/schema/modeler/1.0 に属する executionPlatform と executionPlatformVersion だけを認識し、値を文字列として保持する。片方のみ、空文字、両方の有無を区別し、出力時だけ接頭辞を modeler にそろえる。いずれもない場合は従来の出力を変えない。

独自属性は既存の厳密な照合を通し、未知の追加情報は保護する。別の接頭辞を条件式で使用している可能性がある場合も保護する。実行可能プロセスの許可や実行環境の選択には使わない。
