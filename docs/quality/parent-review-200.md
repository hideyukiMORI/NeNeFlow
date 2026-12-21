# #200　親子レーンの担当変更

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/200)・[ADR 0126](../adr/0126-parent-review.md)　FR-003〜007、ED-006、OP-001〜003、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[親子の注文図](../../crates/flow_storage/fixtures/child-lanes.bpmn)で親レーンだけを営業から管理に改名。両方 Import。外部2ファイルと台帳で現行版と保存済み下書きを再読込して比較した。変更表から配置を除いても次の2件が残る。

| 工程 | 旧版 | 新版 |
| --- | --- | --- |
| 承認 | 営業・審査 | 管理・審査 |
| 注文確認 | 営業・準備 | 管理・準備 |

- #199 時点の比較は両方とも0件。flow_review の LaneAssignment が直接のレーンと親レーンの ID と名前を保持して比較し、変更表の旧・新欄へ出す。階層は LaneParent::review_header と Lane::review_child、工程の所属は Process::lane_of を利用。全子行か独立行との混在かは文書ごとに確認する。親と子の同時改名でも工程1件につき所属差は1件。空レーン、親子集合自身の名称や図形の差は扱わない。親子の新規作図や人事異動の自動判定は対象外。
- cargo fmt -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。テスト追加後に静的検査と cargo test --locked -p flow_storage -p flow_view -p flow_app --lib --no-fail-fast -- lane_review layout_filter child_lane sibling_lanes vertical_children。16件と違反例32件成功。親の ID 変更、追加、解除、同時改名、従来の直下の比較を確認。[横の混在例](../../crates/flow_storage/fixtures/sibling-lanes.bpmn)と[縦の混在例](../../crates/flow_storage/fixtures/vertical-children.bpmn)では修理担当を整備担当へ変更し、子の早番・遅番に表示。独立した完了確認への誤表示なし。
- 1ジョブ、1スレッド、低優先度、オフライン。D の 199-lane-review/parent と 200-parent-review/parent の compare.rs を rustc --edition=2024 で実行。原本不変。変更前後とも ReviewWorker の外部図比較と版比較の全文が一致。変更後も未対応のモデル要素は各4と表示。レーン全体の一致は未判定。画面操作は行っていない。試験結果はそれぞれ report.txt。

全体ゲート・PR・統合・公開は未実施。追加 worktree なし。D:/NeNeFlow/outputs/200-parent-review などの未統合資料は統合・必要反映後に整理する。
