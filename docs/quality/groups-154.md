# #154　グループと分類値、折りたたみ指定の省略

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/154)・[ADR 0081](../adr/0081-groups.md)

ED-040、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[UpdateLabel.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/UpdateLabel.bpmn) で group 2件、分類と無名、空のテキスト注釈、isExpanded 省略のサブプロセスとその独立した空の平面を確認した。Semantic.xsd に合わせて categoryValueRef は同一文書の QName を受け、category と categoryValue は順・ID・属性を保持する。分類値の検索には定義列への索引を用いる。明示のないサブプロセスは折りたたみとして取り込み、主図内で開閉した場合は状態を明記する。

- 低優先度・直列。cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 合格。グループの図とラベルの取り出しで借用の衝突があり、対象の表だけを渡すように修正した。
- `cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib -- group_ subplane_ subprocess_ annotation_text_and plane_order_ v1_fixture` で編集5件と保存11件成功、保存の1件で期待値相違。既存の正規形から開閉指定を除いた入力が正規出力とバイト一致して Native となったため、Native の確認を加え、外部名前空間版で別途 Import を検証した。storage の検査後に `cargo test --locked -p flow_storage -p flow_view --lib -- group_subprocess_expansion subplane_does_not_offer subprocess_hit subprocess_preview manual_task_key` 5件成功。計21件。分類共有、参照不整合、工程削除、開閉、別図、旧版保護を検証。
- [自作図](../../crates/flow_storage/fixtures/grouped-shipping.bpmn) と公開19で D の trial と label を実施。別名作成・Native 再読込・bpmn-moddle 再出力・Import の Process 一致、原本ハッシュ不変、警告なし、XSD 各3段階合格。47 ID・主図20件と24 ID・主図8件。グループかサブプロセスがある残り7例は set.exe で15・22・31が Import、24・29・37は読取専用、12は OutsideProcess。25例の累計は14件編集可・8件読取専用・3件停止。
- [実描画](../design/Groups-154.png) と680×420の縮小表示を確認。分類名と無名の一点鎖線枠を区別し、印刷 HTML に枠2件とエスケープしたラベル1件を確認。実紙印刷なし。#150 の /design 週間上限中につき従来の記号描画を利用した。グループ編集、外部参照、別図専用編集は未対応。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/154-groups に保持し、統合・必要反映後に整理する。
