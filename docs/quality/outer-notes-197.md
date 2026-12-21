# #197　プロセス直下の注釈と内部タスクの関連線を安全に表示する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/197)・[ADR 0124](../adr/0124-outer-notes.md)

ED-083、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[bpmn-js copy-properties](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) のプロセス直下の Association_1 が展開中の Task_1 と TextAnnotation_1 を結ぶ。#196 後の未対応図要素1→0。データ関連4本、順序フロー2本は維持。未対応モデル12・拡張8が残るため ReadOnly(Extension)。

- flow_storage の artifact で注釈と関連に所属プロセスと親を記録し、参照元の工程と照合。異なるプロセス間で親が共に空でも一致させない。既存の階層内関連は維持。プロセス直下で関連と注釈を宣言し、内部のタスクを参照するときに限り、DI 両端を確認して閲覧対象に追加。flow_domain の visible_artifacts で隠れた参照元への線を表示しない。宣言された親は変えない。
- cargo fmt -p flow_domain -p flow_storage → cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回の公開範囲不一致と処理64行を、型を参照索引の範囲で共有し照合を分離して修正。テスト追加後に fmt・Clippy・規約検査、cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- outer_notes inner_annotations association_review annotation_ collaboration_review data_links nested_review subprocess_。33件と違反例32件成功。従来の階層内関連と別名保存、内部どうしの階層不一致、他プロセス、非タスク、別の形状への DI 参照を含む。低優先度、オフライン、1ジョブ、1スレッド。
- 自作図 fixtures/outer-notes.bpmn は既存の出荷準備図から作成し .NET XmlSchemaSet + BPMN20.xsd に適合。D の corpus.rs と実描画ハーネスで自作図の展開・折りたたみ、公開図について保存・編集再開・印刷拒否、原本不変を確認。自作図は1280×720と680×420、折りたたみ1040×720、公開図1140×750。680幅の注釈は省略表示。折りたたんだ図には外の注釈だけ残る。

![展開](../design/OuterNotes-197.png)
![折りたたみ](../design/OuterNotes-folded-197.png)

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/197-outer-notes に保持し、統合・必要反映後に整理する。
