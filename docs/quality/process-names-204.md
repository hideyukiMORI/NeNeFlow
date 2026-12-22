# #204　業務図の名称の変更を確認する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/204)・[ADR 0130](../adr/0130-process-names.md)　FR-001〜012、ED-006 / 062、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[注文図](../../crates/flow_storage/fixtures/child-lanes.bpmn)で process の名称を追加し、内部参加者の名称を変更した。外部図の比較でも台帳を開き直した現行版と下書きの比較でも、#203 では0件だった。#204 では次の2件が表示される。両ファイルは Import で、新版の別名保存後もモデルが一致した。台帳の登録名は変更しない。

| 種類 | 照合した ID | 旧版 | 新版 |
| --- | --- | --- | --- |
| プロセス | Order | 名称なし | 注文から修理まで |
| 内部プール | Office 内の Desk | 受付 | 修理窓口 |

![変更表で名称を比較](../design/ProcessNames-204.png)

- flow_storage の ProcessStart で各宣言の位置・ID・名称を読み取る。単一プロセスの名前は既存の Process に、協調図では flow_domain の CollaborationScope に保持する。flow_review は名称を対応付けに使わず、各プロセスの ID 順に名称と説明文を比較する。内部参加者は単一プロセスの明示的な参加者だけを追加比較し、複数プロセスの図では既存のプール変更を重複計上しない。ID 変更や片側だけなら対応確認待ち。flow_view ではこの2種の名称を他の工程の番号に含めない。縮小図には単一プロセスの内部枠を描かない。保存形式は変更しない。
- cargo fmt -p flow_review -p flow_storage -p flow_domain -p flow_view -p flow_app → cargo clippy --locked -p flow_review -p flow_storage -p flow_domain -p flow_view -p flow_app --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。試験追加後に静的検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_app --lib --no-fail-fast -- process_names participant_ collaboration_ documentation_review purchase_files japanese_report layout_filter section_navigation report_limit hide_layout_preserves uncertain_identity identical_pair cancelled_comparison v1_fixture definition_。アプリ2、比較5、保存24、表示4の計35件成功。違反例32件も成功。空と未指定、改行、再採番、参加者が片側のみ、協調図内のプロセス名を宣言順と逆の ID 順で比較、旧版データの読書きを含む。
- D:/NeNeFlow/outputs/ 以下の 203-collaboration-comparison/names と 204-process-names/names に compare.rs と report.txt。rustc --edition=2024 で実行。原本不変、ReviewWorker の両入力形式で配置を除いた変更表が一致。入力診断は各4件が未対応で残る。Direct2D の1280×720で旧・新の両方、680×420で先頭の変更と次の見出しを確認。画面の手動操作は未実施。低優先度、オフライン、1ジョブ、試験1スレッド。追加作業コピーなし。統合前のため D の記録を保持。全体ゲート・PR・統合・公開は未実施。
