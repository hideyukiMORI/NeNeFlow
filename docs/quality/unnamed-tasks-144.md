# #144　既存のタスクで省略された名称

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/144)・[ADR 0071](../adr/0071-unnamed-tasks.md)

ED-030、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 検証経過

- #143 の [BpmnUpdater.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/BpmnUpdater.bpmn) の原本は ReadOnly(EditRules)。既存の XML に限って name の省略を flow_domain の FlowNode::from_bpmn で記録。保存時のみ省略を許し、改名後は通常の検査に戻す。XML 境界で使用し、編集・保存試験を追加。旧試験で省略を拒否していたケースは同じ図で完全往復と後からの命名を要求し、明示的な空文字と空白は両方拒否する。スキーマ変更なし。
- 低優先度、オフライン、1ジョブ、試験1スレッド。cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib -- unnamed_tasks typed_tasks names_and_membership invalid_drafts v1_fixture point_label で編集3件・保存9件・表示印刷2件成功。移動、命名、取消・やり直し、新規・改名時の名前必須、無効な下書き、旧版を確認。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py、規約負例32件、cargo build --locked -p flow_app --bin flow_app が成功。
- updater.rs と updater.mjs で無加工の公開例を Import、別名保存・Native、bpmn-moddle 10 読込・再保存・再読込（警告なし、32 ID、平面14要素）、Flow で再度 Import とモデル一致。Task_1・Task_2 の名称省略、Task_3 の Foo、自己ループと点ラベル9件を確認。ハッシュ不変。XSD 3段階成功。
- 非表示の専用テストプロセスを Windows UI Automation で確認。初回は置換文字列内の正規表現末尾と引用符が後続文字列へ展開され試験コードが壊れた。関数置換に直して再実行。DPI 120、工程9・経路5、次へ3回、F2、名称「数量確認」、別名保存。原本ハッシュ不変、未編集時の別名保存との差は Task_1 の name 属性だけ。XSD 成功、アプリ終了コード0。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/144-unnamed に保持し、統合・必要反映後に整理する。
