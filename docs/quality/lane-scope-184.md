# #184　展開呼出を含む複数プロセス図でレーンの所属と表示を復元する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/184)・[ADR 0111](../adr/0111-lane-scope.md)

ED-070、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と修正

[MIWG Reference](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) のプロセス直下の工程の中心点と flowNodeRef を PowerShell で照合。B.1.0 は1行目で宣言8に対し11、B.2.0 は宣言24・18に対し39・19。展開された呼出先の3・8工程と、B.2.0 の宣言のない境界イベント8件が余計に数えられ、行の取込が失敗した。A.4.0 は5・2で一致。A.4.1 は縦レーン集合が2組で別の課題。

flow_storage の LaneSet が所有プロセスを記録し、単一プロセスの場合は従来と同じ無指定にする。flow_domain の lane_of がプロセスを照合。所属一覧は複数プロセスの閲覧で宣言のない境界イベントだけを位置由来の候補から除外する。単一プロセス編集の照合は緩和せず、所有者付きの集合の編集は拒否。

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app。試験追加後に fmt・Clippy・規約検査と cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- lane_ child_lane uneven_lane participant_ collaboration_review call_activity orientation_omission。46件と違反例32件成功。所有者違い、通常工程の不足と重複、境界の明示・省略、単一プロセスの編集を確認。オフライン、低優先度、1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/lane-scope.bpmn) は XSD 合格、呼出元の3件だけを宣言順に復元。実装を使った D の corpus.exe で A.4.0 は5・2、B.1.0 は8・7、B.2.0 は24・18。全所属先と位置を照合。A.4.1 は引き続きレーン未表示。全5件で再開と保存を拒否し原本のハッシュ一致。
- [実画面](../design/LaneScope-184.png)は自作図113%・42%、A.4.0 と B.1.0・B.2.0 を出力。自作図と B.1.0 の77%で見出しと呼出内訳を目視。小さな見出しには短縮表示が残る。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/184-scope に保持し、統合・必要反映後に整理する。
