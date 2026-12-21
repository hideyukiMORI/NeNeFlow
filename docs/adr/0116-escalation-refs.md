# ADR 0116　境界エスカレーションの参照を文書内の同種の定義に限定する

受理　2026-12-21　#189　ED-075

[bpmn-js の公開図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/collapsed-subprocess.bpmn)のように process より後にある定義も、従来の RootDefinition の列に記録して前後関係を保つ。ID は他の定義と共通の予約対象にする。境界イベントには参照なしと同じ文書の escalation への参照を認める。QName は既存の名前空間検査を通す。参照先の変更は比較で確認対象にする。

定義の name と escalationCode は省略を区別。structureRef、別名前空間、未解決や別種への参照など、保存して意味を保てない図は編集に渡さない。実行用の図に対する制限も維持する。
