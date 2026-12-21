# #189　境界イベントの escalationRef と同一文書の escalation を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/189)・[ADR 0116](../adr/0116-escalation-refs.md)

ED-075、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[bpmn-js 公開例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/collapsed-subprocess.bpmn)に合わせ、flow_domain の定義列と FlowNode、ID 予約、参照検査、flow_storage の QName 解決・入力・出力、flow_review の確認対象と報告を変更。定義の前後・名前・コード・参照の有無を維持。同一 ID の定義の名前・コードだけを変えた場合の差分表示は対象外。structureRef、送出、実行には未対応。

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。テスト追加後に fmt・Clippy・規約検査、cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- escalation_ message_refs intermediate_event_ids boundary_event global_call。23件中22件成功、正常用の図も未使用の別名前空間宣言を含み ReadOnly(Extension)。別名前空間の宣言は異常系だけに限定して cargo fmt -p flow_storage → cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo test --locked -p flow_storage --lib -- escalation_。変更した2件とも成功、違反例32件成功。保護条件は変更なし。重複ID・別種・空値・外部・未解決・未対応属性と子要素、ID採番、取付先の移動、比較を確認。
- boundary.bpmn の Reply を escalationEventDefinition にして Task_1 への参照を追加。process 直後の定義に name「要確認 & 担当」と escalationCode「E-02」を設定。実装の DocumentFile で Import → 別名保存 → Native、bpmn-moddle で29 ID・11図形と線、参照先の実体、名前・コード・宣言位置を照合、警告なし。再出力後も Import・モデル一致。3ファイルとも XSD 成功、入力不変。
- D の corpus.exe で公開例（case52）から定義1・参照1、未対応モデル0。実行用なので ReadOnly(EditRules)、編集再開・保存拒否。自作図は7工程4経路、編集再開・再保存成功。MIWG B.2.0 は定義・参照なし、未対応モデル36・図6のまま ReadOnly。低優先度・オフライン・1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/189-escalation に保持し、統合・必要反映後に整理する。
