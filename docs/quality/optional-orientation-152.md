# #152　内部プールと横レーンの向きの省略

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/152)・[ADR 0079](../adr/0079-optional-orientation.md)

ED-038、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[sequenceFlow-ordering.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/sequenceFlow-ordering.bpmn) で #151 が確認した isHorizontal の省略を保持する。BPMNDI.xsd の BPMNShape で任意。内部参加者と横レーンごとに属性の有無を記録する。XML 属性の照合は変更せず、明示の縦向きは保護する。改名・並べ替えは元の指定を保持し、追加レーンは従来と同じく横向きを明記する。

- 低優先度・直列。cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 合格。`cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib -- orientation_ participant_ uneven_lane lane_declaration_order optional_label_lane boolean_attributes transfer_and_lane_reorder v1_fixture` 19件成功。指定混在、無名、改名・移動・追加、縦向き false と 0、不正値、参加者の印刷、旧版バイト一致。
- D の ordering.rs と ordering.mjs で18の未変更原本から DocumentFile::open → 別名作成 → Native → bpmn-moddle 書出し → Import。32 ID、平面13件、所属4件と2件、データ参照、内部参加者と横レーンの向きの省略、図の順と Process 一致、原本ハッシュ不変、警告なし、XSD 3段階合格。
- #148 の25例で参加者・レーンに向きのない図を検索。18 は編集可能になった。残りの37・38・39も D の set.exe で確認。順に拡張保護、複数プロセスで停止、入れ子レーンの図の保護を継続。前回の他21件と合わせて12件編集可・10件読取専用・3件停止。縦向きの作図、外部プールの向き省略、任意の回転は扱わない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/152-orientation に保持し、統合・必要反映後に整理する。
