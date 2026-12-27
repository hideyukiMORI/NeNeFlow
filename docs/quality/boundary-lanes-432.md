# 担当レーンと境界イベントの併用

2026-12-27　[#432](https://github.com/hideyukiMORI/NeNeFlow/issues/432)　親 #361　[ADR 0200](../adr/0200-boundary-lanes.md)

PM-001・002、ED-007・028・060・147・148、ARC-001・004・008、RS-002・005・012、QLT-001・008・012・013、GIT-001〜004。依存、スキーマ、例外の追加なし。

## 編集と保存

- 白紙からレーンと境界を両順で追加した。タスクを別の行へ移すと取付位置と経路が追従し、所属参照も一緒に移る。中央揃え・上下入替後も円は活動の縁に残る。レーン削除では両方を残し、境界削除ではその参照を外す。取消・やり直しを確認した。
- 下辺に付けると円の中心は行内でも下端がはみ出す例で上辺を選択。既存の円がはみ出すレーン追加と、所属が分かれる移動を拒否した。5個目の境界が右辺にある場合も、隣の工程と重なる中央揃えを拒否した。
- [メッセージとタイマーの例](../../crates/flow_storage/fixtures/boundary.bpmn)で活動を移して2行を追加。別の行へ移動後に所属差分3件、保存前後のモデル一致を確認。flowNodeRef の欠落・重複・別行への誤記は編集用に再開できない。

## Windows での確認

[作図例](../design/BoundaryLanes-432.png)は外部プール2つ、受付担当・処理担当、割込・非割込の境界受信各1つ、終了2つ、経路5本。編集画面の入力処理を直接駆動し、イベント一覧、命名、メッセージ割当、割込の変更と取消、保存再開を確認。Direct2D で 1180×720、680×420、960×640 の150%を出力。印刷 HTML に両方の行名、通知名、終了名が入ることを照合した。

初回は通知名と終了名が行の区切り線に重なった。例の活動と終了を上へ移して再描画した。ラベルや配線の自動衝突回避、内部境界とレーンの併用、実機キー・IME、紙への印刷、他言語は今回の検証外。PM-001・002 は継続。

## 試行と結果

- `cargo test --locked -p flow_edit -p flow_storage --lib -- boundary_lane boundary_message boundary_event lane_member align_respects transfer_and_lane` は編集8件、保存13件成功。Clippy で保存テスト2件の複雑度が11と12だった。重複する確認を整理し、不正な参照の検査を分離。変更した3クレートで `cargo clippy --locked -p flow_domain -p flow_edit -p flow_storage --all-targets -- -D warnings` 成功。側面の例を追加後、同じ2クレートの `--lib -- boundary_lane boundary_event_moves_with_host` は3件と2件成功、編集テストの Clippy も成功。件数には重複がある。
- `cargo build --locked -p flow_app --bin flow_app --message-format=json` の成果物を使用。検証用の描画プログラムは初回にマクロ依存先が不足し、ビルド記録の DLL とリンク先を含めて再構築した。D:/NeNeFlow/outputs/432-boundary-lanes/ に再現用ソースと試料を保管。preview3.rs は flow_view/src の検証用コピーで実行し、#428 と同じ frame_device を使用した。
- `verify.exe` で割込変更の比較1件、台帳確定、旧版からの下書き復元とバックアップ復旧後のバイト一致を確認。`node verify.mjs` で3画面の保存例と割込変更版を bpmn-moddle で照合・再保存し、警告0件。`verify.exe compare` で4件とも編集用取込、比較差分0件、境界削除・取消と原本不変を確認。XSD は lxml 未導入のため .NET の XmlReader を使用。スキーマの対象名前空間を明示し、初回3件を含む11ファイルが BPMN20.xsd に合格した。
