# ADR 0055　外部文書の標準属性をモデルに保持する

受理　2026-12-21　#128　ED-014

[ADR 0031](0031-external-bpmn.md) の属性照合を維持し、BPMN20.xsd の definitions.id / name / exporter / exporterVersion と process.name をモデルと XML で往復させる。exporter と exporterVersion は入力由来の値を保ち、Flow の製品名や版には差し替えない。文書 ID も図内で一意とし、新規要素の採番に含める。

既存の targetNamespace 正規化、図の補助 ID 再生成、別名保存、未知の属性と実行可能文書の保護を変えない。属性のない旧形式はバイト列が変わらない。作成元の認証・任意の独自属性の保存・変更表への属性追加は行わない。
