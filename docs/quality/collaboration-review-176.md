# #176　単一平面の複数プロセスの閲覧

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/176)・[ADR 0103](../adr/0103-collaboration-review.md)

ED-062、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 複数の業務を含む図の閲覧

flow_storage の ReferenceIndex / Scopes / Connection で宣言順を使って前方・後方参照を解決。flow_domain の FlowNode に所有プロセスを残し、自動プールの生成を抑止。単一の ID は与えない。flow_view は内部の工程を塗りつぶさず、枠の内側でも工程と線を選べる。未知の要素を復元しての保存は行わない。

## 公開試験図と自作図

#169 および #148 の ProcessCount を再現した資料を D の set.rs で確認。下記の表示可能な5件は XML Schema 検証合格、原本不変、直接の保存・EditSession::resume を拒否。工程数には内部プールを含む。

- [MIWG A.4.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.4.0.bpmn) は18工程15線、うち通信2線、2レーン。明示されたプールは1つ。[A.4.1](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.4.1.bpmn) は19工程15線、2プール。拡張と複数の laneSet は未再現。B.1.0 は InvalidSource（170行）、B.2.0 は InvalidTarget（文書末尾）。呼出アクティビティを含む。これら2件はまだ開けない。
- bpmn-js [38](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.messageFlow.bpmn) は2プールと通信1線、[54](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes-flow-nodes.bpmn) は3プールを含む7工程4線。自作 partners.bpmn は6工程3線。[実画面](../design/Partners-176.png)。
- D の first と partners-final では自作図の通信線とプール名が重なった。second で左上に変更。A.4.0 の93%では Lane 1 と開始イベント、34%ではさらに一部の文字が重なる。A.4.1 の83%で一部の終了ラベルに枠線が重なる。描画は既存のプール表現を使用。Claude /design は #175 で週間上限を確認済み。

## 検証

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app。初回は finish が61行のためプロセス数の確認を移動。テストの複雑度11はアサーションの書き換えだけでは変わらず、所属確認と保護確認に分離して合格。表示調整後も flow_view の fmt・Clippy・規約検査合格。違反例32件。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- collaboration_review participant_ message_round_trip pool_ message_tasks invalid_ids_and_process_scope external_inspection unsupported_external forward_references review_only boundary_event で保存28、編集1、画面4、比較2件合格、比較1件失敗。プロセス ID がない場合は比較できない既存の制限を確認し、所属差の比較を見送った。ADR 0103 も同時に修正。cargo fmt -p flow_review → cargo clippy --locked -p flow_review --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_review --lib -- collaboration_review uncertain_identity boundary_event で同一性の確認を含む3件が合格。重複を除いた最終例は計37件。9通りの異常な参照や宣言、平面も検査した。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/176-collaboration に保持し、統合・必要反映後に整理する。
