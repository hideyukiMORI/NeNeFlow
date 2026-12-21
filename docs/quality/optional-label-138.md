# #138　矩形を省略したラベルと識別子

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/138)・[ADR 0065](../adr/0065-optional-label.md)

ED-024、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査・変更

- GitHub の bpmn-js で [横レーン](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.only.bpmn)、自動配置、検索、折りたたみサブプロセスの例を調査。実行可能プロセスやデータ・注釈等の非対応要素があり、公開例自体の編集対応とは扱わない。DI.xsd と BPMNDI.xsd の任意の Bounds を確認。開始時 CPU 11%。
- Label に存在、任意の矩形、書式、ID を集約。各所有者で未指定の矩形は作らず、移動時は既存の位置だけを移動。参加者やサブプロセス等の組込み表示に名前を重ねない。採番でラベル ID を予約。仕様上保存可能になった空ラベルの旧保護試験は、同じ入力で取込と再出力を確認し、未知属性の保護を別途確認するように更新。依存・スキーマ変更なし。
- 編集補助の非同期完了前に関数を参照し失敗、終了後に再取得した。

## 試験

- 低優先度、オフライン、1並列。`cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py`、`cargo build --locked -p flow_app --bin flow_app` 成功。`cargo test --locked -p flow_storage -p flow_review -p flow_edit -p flow_view --lib -- optional_label label_bounds label_style participant_ lane_membership unsupported_external_details qualified_participant v1_fixture` 編集1、比較1、保存16、印刷2の20件成功。試験追加後 flow_storage の fmt、Clippy、規約検査（負例32）も成功。
- [自作の受付図](../../crates/flow_storage/fixtures/optional-label.bpmn) で参加者の位置と ID、レーンの空ラベル、タスクの矩形なし・ID・書式参照を確認。D の optional.rs と optional.mjs による DocumentFile Import → 別名保存 Native → bpmn-moddle 10 → Import。14 ID、3図形。モデル一致、警告なし、原本不変、XSD 3件合格。実機の新たな UI 操作は未実施。
- 次の外部例として Camunda Modeler の実行先属性を GitHub 検索。実行可能文書の保護は別途維持する。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/138-optional-label に保持し、統合・必要反映後に整理する。
