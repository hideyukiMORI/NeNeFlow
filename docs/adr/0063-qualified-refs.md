# ADR 0063　同じ文書の対象名前空間を参照する QName を解決する

受理　2026-12-21　#136　ED-022

Semantic.xsd と BPMNDI.xsd の型に合わせ、incoming・outgoing の本文、participant の processRef、messageFlow の sourceRef・targetRef、BPMNPlane・BPMNShape・BPMNEdge の bpmnElement、BPMNLabel の labelStyle を対象にする。XML 境界で要素ごとの有効な接頭辞が definitions の空でない targetNamespace と一致する場合のみ文書内のローカル名へ変換し、既存の参照・所属・保存後の再解析で検証する。接頭辞を外す前にスコープの再束縛を確認する。別名保存では ADR 0031 のとおり Flow の名前空間に正規化する。

sequenceFlow の接続先、default、flowNodeRef は IDREF なので変換しない。条件式は書き換えない。未宣言、別の名前空間、未知の属性と追加要素は保護する。参照先ファイル・ネットワークは解決しない。
