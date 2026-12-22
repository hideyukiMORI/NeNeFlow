# ADR 0115　表示の重なり順だけで境界イベントを取付先より前面に置く

受理　2026-12-21　#188　ED-074

[bpmn-js の横レーン図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.bpmn) で境界イベントの宣言がタスクより先にあるため、円の半分がタスクで隠れる。flow_view の projection で可視工程を通常工程・境界イベントの順に分け、それぞれの相対順序を保つ。作図・比較・印刷の描画で共有し、クリックは逆順とする。

モデルの宣言順、保存時の DI、キーボードの巡回順、親の開閉による表示条件は変更しない。
