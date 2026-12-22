# #168　順序フローの即時指定と条件式ID

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/168)・[ADR 0095](../adr/0095-flow-attributes.md)

ED-054、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査と変更

#167 の [bpmn-js 例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/conditional-flow.bpmn) で残った2属性を [OMG BPMN 2.0.2 の順序フロー](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=127) と照合。flow_domain の SequenceFlow が即時指定の有無と条件式 ID を持つ。条件本文や言語を変更しても ID は保持、条件をなくすと解放。文書内 ID 集合から flow_edit の採番へ反映。flow_storage の Connection、Qualified と出力で 1/0 を含む明示値を往復。flow_review の比較一覧で式本文と独立に即時指定・条件式 ID の差を示す。新たな実行機能や独自スキーマは加えない。

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py。初回 Clippy は比較項目の組立が62行で停止、対応済みの線の処理を分けて合格。違反例32件。cargo build --locked -p flow_app --bin flow_app 成功。
- D の set.rs で公開原本は必須 targetNamespace 欠落のため保存拒否。#167 で名前空間のみ補った ns0 を初めて Import。14工程16線、66 ID、図上30件、式2件は評価しない。trial.rs で別名保存・Native 再開後、bpmn-moddle に渡し即時指定3件、条件式 ID 2件を確認。警告なし。再出力も Import。原本ハッシュ不変。
- 外部再保存後の厳密な全体比較は不一致。diff.rs と Compare-Object でフォントの 12.0 → 12、既定の式言語・型言語とタスクの開始数・完了数・補償フラグの省略を特定。試験用の期待値だけにその差を反映して normalized.rs で比較し一致。製品側の検証は変更していない。試験入力・保存版・外部再保存版の XSD 合格。
- fixtures/inclusive.bpmn の Flow_2 と Flow_3 に真・偽と式 ID 2件を加えた D の own-source.bpmn も確認。35 ID、図上15件。省略・真・偽を外部で区別し、3段階の XSD に合格、外部再保存後も厳密一致。原本不変。
- cargo test --locked -p flow_review -p flow_storage -p flow_edit --lib --no-fail-fast -- sequence_attributes inclusive_gateway condition_text distinguish_inherited change_kinds_share intermediate_event_ids boolean_ message_round_trip 合格。編集3、比較4、保存9の計16件。ID 競合、不正な真偽、メッセージフローへの指定、式編集・削除、採番と比較を確認。低優先度、オフライン、1ジョブ・1スレッド。
- 次の公開試料を探し [BPMN MIWG の Reference](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) の A・B 系8件の記述を確認。ISO-8859-1 宣言、独自の名前空間や複数プロセスを含むため別途評価する。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/168-flow に保持し、統合・必要反映後に整理する。
