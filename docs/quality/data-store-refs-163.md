# #163　データストア宣言と図形の参照先を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/163)・[ADR 0090](../adr/0090-data-store-refs.md)

ED-049、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 実装

flow_domain の DataTarget がオブジェクト参照、宣言を指すストア、未指定のストアを区別。RootDefinition にストア宣言を含め、採番時に ID を予約する。flow_storage は全宣言を収集後に種類ごとに参照解決し、宣言と図形の担当する名称を分けて出力。flow_view は画面と印刷の記号に同じ種別判定を使用。実データへの接続や新規作成、データ関連線は対象外。

## 記録

- GitHub から bpmn-js の dataStoreRef 使用例を検索。[Camunda Modeler の図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/DataStoreBehavior.connect.bpmn) は内部プールに isHorizontal の false があるため ReadOnly(Diagram) のまま。D の別コピーで true に変更すると3工程・2線で Import、保存と再開に成功。[実行属性と状態を含む図](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/MoveElements.collaboration-association.bpmn) も読取専用。[複合例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/complex.bpmn) は記法の調査のみ。#148 の29は12工程・1線、未対応モデル2、未対応図形0で読取専用。set.rs で読取専用の書出し拒否と原本不変を確認。
- cargo build --locked -p flow_app --bin flow_app。fixtures/store-refs.bpmn を開き、D の trial.rs と trial.mjs で別名保存・再開、bpmn-moddle 再出力と再取込。41 ID・図上18件、図上の配送記録と宣言の配送データベース、別のオブジェクト参照を照合。再取込後モデル一致、原本ハッシュ不変、警告なし。原本・保存後・再出力の XSD 検証合格。
- cargo test --locked -p flow_storage --lib -- data_store_refs data_references group_ message_refs qualified_ 17件合格。未指定・共有・前方参照、同一文書の QName、名前省略、誤参照・重複・追加属性・状態の保護を確認。
- cargo fmt -p flow_domain -p flow_edit -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格。試験追加後は flow_storage の Clippy と規約検査を再実行。違反例32件、オフライン、低優先度、1ジョブ・試験1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/163-stores に保持し、統合・必要反映後に整理する。
