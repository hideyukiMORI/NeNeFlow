# #129　外部ラベルの位置・大きさを保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/129)・[ADR 0056](../adr/0056-label-bounds.md)

ED-015、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応と制約

#128 の 0beeb92 と bpmn-js の公開サンプル調査を受けて開始。既存 Issue を照合し CLI で登録。開始時 CPU 3%。D 上の BPMNDI.xsd、DI.xsd、ADR 0031 を確認。flow_domain に任意のラベル矩形と移動を追加し、flow_storage の入出力、flow_view の既存の表示・選択・全体表示・印刷、flow_review の配置差と報告に反映。依存とスキーマ変更なし。

書式指定のない開始・終了イベント、排他・並列ゲートウェイ、経路を対象とする。位置指定のない自動配置、条件・既定の表示優先順は維持。書式、空のラベル要素、対象外の種類は保護。移動は工程に追従し、線単独の付け替えでは指定位置を保つ。手動のラベル位置編集、書式・フォント互換、別プロセスの変換は含まない。比較図そのものは従来の簡易表示で、ラベル差は変更表に出す。

## 試行と検証

- [出荷図](../../crates/flow_storage/fixtures/labelled-shipping.bpmn)に6つの位置指定。実描画は [1280×720](../design/LabelBounds-129.png) と 680×420。最小時は34%表示となり、特に「確認完了」と近隣の図形の間隔が狭い。指定位置を優先するため低倍率では文字が重なり得る。試験補助の非同期結果の参照が早すぎた一度は終了後に再確認。Windows DPI 120 の試験専用 PID と UI Automation で外部図を開き、Gateway_1 を「同時に確認」に改名。位置保持.bpmn へ別名保存。原本ハッシュ不変、改名と名前空間以外の全文一致。物理キー・Narrator・実印刷は未確認。
- D の #128 で導入した [bpmn-moddle](https://github.com/bpmn-io/bpmn-moddle) を読み取り利用。Node の権限は対象の試験領域に限定。別名版から planeElement の label.bounds を抽出し6件、fromXML・toXML・再読込で警告0件。再出力は Flow の DocumentFile::open で Import、モデル一致。入力・別名版・外部再出力の3件で [XSD 検証](parallel-123.md#xml-schema-との照合) 成功。
- 低優先度、1ジョブ、オフライン。cargo check --locked -p flow_storage、アプリのビルド成功。cargo test --locked -p flow_storage -p flow_edit -p flow_view -p flow_review --lib -- label_bounds unsupported_external_details document_attributes_survive subprocess_move subprocess_lane_shift transfer_and_lane message_round_trip v1_fixture purchase_files print::tests painter::editor::labels で編集3件成功後に両経路座標がないラベル差の変更表で fmt::Error を再現。両方座標なしでも差を報告するよう変更し、cargo test --locked -p flow_storage -p flow_view -p flow_review --lib -- label_bounds unsupported_external_details document_attributes_survive inserted_bend_and_caption message_round_trip v1_fixture purchase_files print::tests painter::editor::labels の23件が成功。重複を除き計26件。Clippy 指摘の XML 出力 62/60 行と印刷 64/60 行は経路・外部ラベルの出力を分離。cargo fmt、cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32）、cargo test --locked -p flow_storage -p flow_review -p flow_view --lib -- label_bounds purchase_files print::tests の12件、cargo build --locked -p flow_app --bin flow_app 成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/129-labels に保持し、統合・必要反映後に整理する。
