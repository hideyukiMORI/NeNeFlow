# #199　工程の所属レーンを比較する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/199)・[ADR 0125](../adr/0125-lane-review.md)　FR-003〜007、ED-006、OP-001〜003、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 承認工程の所属が変わる場合

[外部形式の注文図](../../crates/flow_storage/fixtures/uneven-lanes.bpmn) から二つの入力を用意し、新版の Review レーンの名前だけを審査から経理へ変更した。両図とも Import。#198 で変更表が0件になることを確認した。同一由来を指定して比較した修正後の結果は次の通り。

| 工程 | 旧版 | 新版 | 配置を除く表示 |
| --- | --- | --- | --- |
| 承認・Approve | Review・審査 | Review・経理 | 工程の所属レーン 1件 |

- flow_review の review_flows が同一プロセスで ID と種別が一致するノードに Process::lane_of の両側の参照を付ける。ChangeItem が直下の工程のレーン ID と名前だけを照合。japanese_report が旧新の工程と所属を出す。flow_view の labels が配置を除く表示でも工程の番号を引く。保存形式は変更なし。
- ファイル二つと、台帳への登録・下書き保存・再読込後の現行版と下書きの二通りで、配置を除いた変更表が一致。低水準の review_flows に直接渡した場合と、アプリの ReviewWorker::submit / submit_versions でもそれぞれ照合した。app は ParsedPair が旧新を閲覧専用へ投影しレーン単体を未対応に数えるため、旧新各2件の対象外表示を維持。#198 の未対応0件は直接呼出しの値。全体の一致は保証しない。
- cargo fmt -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。テスト追加後に静的検査と cargo test --locked -p flow_review -p flow_view -p flow_storage --lib --no-fail-fast -- lane_review node_name layout_filter purchase_files change_kinds stable_order uncertain_identity subprocess_parent collaboration_review japanese_report node_bounds typed_tasks。22件。cargo fmt -p flow_app → cargo clippy --locked -p flow_app --lib --tests --no-deps -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_app --lib -- lane_review hide_layout_preserves approval_pair_has。3件。違反例32件成功。低優先度・オフライン・1ジョブ・1スレッド。実際の工程移動、同名別 ID、追加・解除、表示切替、型不一致、レーン並べ替えを含む。D の lane1 と lane2 に rustc --edition=2024 で作成した比較用プログラム、原本不変の確認、変更表の記録を保存。アプリは比較結果の文字列まで検証。画面操作は行っていない。
- 比較するのは工程ごとの直接のレーン。空のレーンや親レーン名だけの変更、手順書や個人の変更は対象外。所属の確認ができない場合はその旨を表示する。レーン名の変更で実際の担当者が交代したとは限らない。再採番を自動で同一視しない。

全体ゲート・PR・統合・公開は未実施。追加 worktree なし。D:/NeNeFlow/outputs/199-lane-review に未統合の検証物を保管し、統合・必要反映後に整理する。
