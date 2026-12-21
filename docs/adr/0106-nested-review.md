# ADR 0106　多段の埋め込みサブプロセスを親子関係付きで閲覧する

受理　2026-12-21　#179　ED-065

[bpmn-js の公開例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) は subProcess 内にさらに subProcess を置く。入力の深さの制限を維持し、XML の開始・終了ごとに親の ID を積み下ろし、工程と順序フローの直近の親を保持する。多段の文書では階層を越えた順序フローや取り付けを許さない。祖先が折りたたまれた場合は孫以下の工程と線も隠す。多段の編集や保存は既存の単層編集の前提を変更するまで認めない。
