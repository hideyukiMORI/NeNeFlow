# #145　手作業タスクの作図・取込

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/145)・[ADR 0072](../adr/0072-manual-task.md)

ED-031、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 方針と変更

- [OMG BPMN 2.0.2 図10.18](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=191) を確認。非表示の Claude に Canvas のプラグイン・スキルを指定して /design を依頼したが週間上限で助言なし。既存の 20×20 の記号方式を使い実描画で確認した。[画面](../design/Manual-145.png)・[自作の箱詰め例](../../crates/flow_storage/fixtures/manual-shipping.bpmn)。
- flow_domain・flow_edit に手作業タスクと共通の条件・採番・履歴。flow_storage に manualTask 読み書き。flow_review に種類名を追加。flow_view の作図・比較・印刷に共通の手の輪郭。配置は M、数字キーは変更なし。12言語の表示名と案内を追加。高さ420のとき作図12行のピッチ16、レーン操作の下端392。従来の未対応要素検査には scriptTask を使用し、manualTask は別途未知の属性・担当者要素の保護を検査する。依存・スキーマ変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py。初回は取込試験の複雑度11、次は Tool::bounds の61行を指摘。正常系と保護の試験、パネル幅を分離して成功、規約負例32件成功。cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib -- manual_task typed_tasks unnamed_tasks unsupported_external_details parallel_tool lane_controls every_language v1_fixture が編集2・保存比較9・表示印刷8件成功。既存 ID での種別変更、未命名、各言語、操作領域、印刷、旧版保存を含む。cargo build --locked -p flow_app --bin flow_app 成功。
- D の packing.rs・packing.mjs で Import → 別名保存 → Native → bpmn-moddle 10 読込・再保存・再読込（警告なし、31 ID・平面14要素）→ Import でモデル一致。手作業の型・名称・前後の接続を照合。原本ハッシュ不変、XSD 3件成功。
- 画面の実描画を日本語1280×720・680×420とドイツ語680×420（125%）で目視確認。小画面の長いドイツ語ツール名は省略、プロパティは全文表示。Windows UI Automation の専用非表示プロセス、DPI 120、外部図に M → Enter → 伝票を封入 → 別名保存。工程7から8、経路7。Task_3 と Task_4 の manualTask と名称、原本ハッシュ不変、XSD 成功、終了コード0。各国語訳の母語話者確認は未実施。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/145-manual に保持し、統合・必要反映後に整理する。
