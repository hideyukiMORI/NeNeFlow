# #124 ユーザータスクとサービスタスクの検証記録

2026-12-21 JST　[Issue #124](https://github.com/hideyukiMORI/NeNeFlow/issues/124)・[ADR 0051](../adr/0051-task-types.md)・[対応表](../BPMN_COVERAGE.md)・[出荷例](../../crates/flow_storage/fixtures/task-shipping.bpmn)・[画面](../design/Tasks-124.png)

## 事前調査と変更

- [#123 で再現した接続先エラー](parallel-123.md#外部図のタスク種別)を出発点とした。OMG BPMN 2.0.2 §10.3.2 図10.11・10.17を参照。仕様検索は初回の結果形式の取り違えを修正し、本文を再取得。Claude を非表示で /design と Canvas 指定で起動したが週間上限で助言なし。実際の描画で配置を検討した。
- Git の所有者エラーは所有者側の照会で解消し、全体設定は変更していない。未完了課題を確認し、承認後に GitHub 連携から新規登録を試行。403 のため gh issue create で1件登録。git fetch origin main 後、3a3a6b7 から feat/124-task-types を作成。並列を使う受入図を扱うため #123 の 925e199 までをローカルで fast-forward した。#124 単独の差分は 925e199 から。統合時は #123 を先に取り込み、差分の重複を避ける。
- ED-003〜010、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012、QLT-008 / 012 / 013、CNF-002、GIT-001〜004。waiver なし。依存、保存形式の版、公開済みタグは変更なし。
- flow_domain と flow_edit は3種の名称検査、矩形、Task の採番、接続・条件・履歴を共有。flow_storage は XML 読取と書出の型を追加。flow_review は同じ ID でも型が異なる組を確認対象にし、型名を表示する。
- flow_view はキー6・7、9行の作図ツール、配置時の名称入力、選択時の種類、業務一覧、12言語、印刷・画面・比較を更新。翻訳の一括編集では初回にメッセージ定義ファイルも候補に入ったため、変更前に対象を12言語に限定し直した。UI Automation にも選択工程の種類を追加。種類の選択は新規配置時。既存タスクの型変換は対象外。

## 取込前後

同じ6件を DocumentFile::open で開き、前後で原本バイトを比較した。事前の XML 構造検証には [#123 と同じ bpmn-io の XSD](parallel-123.md#xml-schema-との照合) を使用した。

| 対象 | 925e199 | #124 |
| --- | --- | --- |
| 外部名前空間のみ変更 | Import | Import |
| Task_1 のみ serviceTask | InvalidTarget | Import |
| Task_2 のみ userTask | InvalidTarget | Import |
| 汎用、ユーザー、サービス混在 | InvalidTarget | Import |
| 混在例に potentialOwner を追加 | InvalidTarget | ReadOnly(Structure) |
| 混在例に implementation を追加 | InvalidTarget | ReadOnly(Attribute) |

全件7工程・7経路で開き、原本は不変。旧並列図の Native 判定を維持した。試験用の Rust プログラムを rustc でビルド済みのライブラリに接続し、混在例を write_bpmn で書き出した。read_bpmn で Process の一致を確認し task-shipping.bpmn として収録した。以前の「未知の要素」の試験は manualTask で継続し、旧入力と同じ図形なしの userTask には MissingDiagram を期待する別試験を追加した。

## 自動検査

他作業への負荷を避け、低優先度、オフライン、Cargo 1ジョブ、試験1スレッド。次は実行したコマンドの要約。重複を除く対象試験は編集4件、保存・比較7件、画面・印刷15件の合計26件が成功。

```powershell
cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view
cargo build --locked -p flow_app --bin flow_app --message-format=json-render-diagnostics > "$out/build.jsonl"
cargo fmt -p flow_edit -p flow_storage -p flow_view
cargo test --locked -p flow_edit -p flow_storage --lib -- typed_tasks v1_fixture_stays_readable purchase_round_trips parallel_shipping unsupported_external_details
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- typed_tasks print::tests parallel_tool lane_controls every_language_has_unique_metadata task_lines_balance task_uses_measured language_switch_preserves new_placement
cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_view --lib -- typed_tasks_prompt business_caption localized_feedback_follows language_switch_preserves
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
cargo fmt -p flow_domain -p flow_edit -p flow_storage -p flow_review -p flow_view -- --check
cargo test --locked -p flow_edit --lib -- rejection_preserves_the_document_and_next_id reloaded_ids_survive_gaps repeated_names_keep_distinct
```

- 最初のビルドは13.06秒。空白名の試験はドメイン側の TaskNameRequired を直接期待して失敗した。EditRejection への変換を確認して EmptyName に修正し、取消と次の ID も確認した。編集と保存を再実行し8件成功。
- 画面の13件成功後、Clippy が記号描画の引数5個と業務表示の複雑度11を検出。不要な self を外し、表示位置を独立して判定。5クレートの Clippy、規約検査（negative proofs 32件）、再ビルドが成功。
- 選択した種類の読上げ用情報と狭い業務表示の検査を追加後、表示関連4件、flow_view の Clippy、規約検査、再ビルドが成功。最後に書式と欠番・同名・拒否後の採番3件を確認した。

## Windows と描画

1. 低い画面ではツールを21 DIP間隔にし、見出しを省いてレーンと選択ボタンを維持。通常は24 DIP。幅が狭く高さも不足する場合、業務番号の補助表示は操作欄と重ならないときに限る。行境界を6サイズ、業務番号の配置を高さ420〜550で確認。
2. 実装の Painter を試験プログラムから呼び、描画バッファを PNG に記録。日本語100%の1280×720と680×420で確認。英語125%の初回は高さ462のピクセル換算で出力側と検査側の端数処理が異なり、試験プログラムが長さ不一致を検出。整数ピクセルになる680×464で出力した。36%に縮小した図で名称が切れたため、幅と高さの小さいタスクは文字を10 DIPにし余白を調整。両言語で出荷例の名称と記号を確認。描画処理の分割後に3枚を再出力し SHA-256 が調整後の3枚と一致した。
3. Windows 125%（120 DPI）の非表示の試験用プロセスだけに UI Automation とキー相当のメッセージを送った。6・7で各ツール名と初期入力を確認し「承認する」「台帳に登録」を配置。工程数は2→取消で1→やり直しで2。承認登録.bpmn に別名保存し userTask と serviceTask の ID と名称を照合。
4. 別プロセスで再読込し両方を選択。外部混在例は別名保存し、原本不変と出荷例とのバイト一致を確認。読取専用2件では理由の表示と別名保存の無効化を確認。最終ビルドで保存した図を再度開き、選択情報に ID、名前、日本語の種別が揃うことを確認。いずれも正常終了。
5. .NET XmlSchemaSet と XmlReader で出荷例、出荷取込.bpmn、承認登録.bpmn を検証し3件成功。前2件の SHA-256 は 11FB3F713DF8AF69FA53FB136019D0759AF0DB39129E2FDBA2A96D4808FCC9E4。印刷用 SVG は人と歯車の異なる経路と文字領域を試験した。

## 収録前の確認

変更対象48ファイルを Git の差分・未追跡一覧と照合し、git diff --check で空白エラーなし。変更した資料のローカルリンク244件は見出し部分を除いて参照先の存在を確認した。

## 残る確認

実際の読み上げ、物理キー、紙への出力、全言語の話者確認、他ツールでの編集往復は未確認。明示的な入出力参照や任意の属性を含む外部図の全保存には未対応。BPMN 全体の適合や実行機能は扱わない。Ready 前の pwsh -NoProfile -File ./eng/check.ps1 は未実施。PR、統合、次版公開は未実施。

追加 worktree なし。D:/NeNeFlow/outputs/ 配下の task-types-design（比較入力と調査）、124-task-types（検査プログラム・ビルドログ・保存図・描画ソースと画像）、123-parallel（前提のスキーマ等）は、未統合のため再現と照合用に保持。統合・必要反映後に整理する。
