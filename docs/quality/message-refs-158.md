# #158　メッセージの宣言と参照先を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/158)・[ADR 0085](../adr/0085-message-refs.md)

ED-044、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応

#157 で読取専用だった [bpmn-js の LabelBehavior](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/LabelBehavior.bpmn) を対象にした。flow_domain の RootDefinition と Process が message と category をプロセスの前後に分け、宣言列から分類値の索引を作る。flow_storage は定義 ID と messageRef を独立して扱い、同一文書の QName のみ解決する。flow_edit が再開時に予約する ID にメッセージを含める。flow_review で参照先変更は要確認にして旧・新の ID を表示。宣言自体の改名や未使用の宣言は個別比較の対象外で、比較の制約件数に含む。

## 記録

- GitHub の既存課題と公開例を照合。別の [BpmnRules.process](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.process.bpmn) にはイベントサブプロセスやリンク定義などもあり今回の対象外。メッセージフローの参照、外部文書、プロセスと協業の間など再現できない宣言順は引き続き保護。
- cargo build --locked -p flow_app --bin flow_app の実装で公開例は Import、7工程・順序フロー1本・補足7件。D の public1.rs と public1.mjs により Flow 保存と Native 再開、bpmn-moddle 再出力と Import 再開を検証。40 ID・図上15件、分類とプロセスと2宣言の順序、名前省略と指定、2つの参照先、グループの分類値を確認。
- fixtures/message-refs.bpmn を trial.rs と trial.mjs で同じ経路に通した。30 ID・図上11件。受信と送出が同じ注文を参照し、前置メッセージ・分類・後置メッセージと & を含む名前が保持された。2例とも原本のハッシュ不変、モデル一致、警告なし。原本・保存後・外部再出力の計6件で XSD 検証合格。
- cargo test --locked -p flow_storage -p flow_edit -p flow_review --lib --no-fail-fast -- message_refs intermediate_ group_ qualified_ message_round_trip participant_supports_new_messages subprocess_parent_change 20件合格。参照元削除後の共有、異種 ID・未解決・空・外部 QName・重複・追加属性と子要素の保護、ID 再利用防止、比較、分類の後置を確認。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格。違反例32件。オフラインで低優先度1ジョブ、試験1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/158-refs に保持し、統合・必要反映後に整理する。
