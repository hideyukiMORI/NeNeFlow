# 接続後の入出力項目を編集し、未接続項目を削除する

2026-12-23 JST　[#400](https://github.com/hideyukiMORI/NeNeFlow/issues/400) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0185](../adr/0185-parameter-fields.md) · [属性](../design/ParameterFields-400.png) · [種類](../design/ParameterKind-400.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・112〜118・129〜133、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #399](https://github.com/hideyukiMORI/NeNeFlow/pull/399) の bde8f85。手元655件、[CI 1](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51275432593)・[CI 2](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51275432675) の成功、#398 終了、main 同期と試験用 exe・pdb・生画像の整理を確認。

## 設計と変更

- flow_domain と flow_edit の Edit::ChangeParameter はタスク ID と項目 ID で一つの項目を指定する。名称、状態名、isCollection のいずれか一つの変更、または項目自体の削除を履歴に積む。集合内の所属・任意・実行中参照をすべて整理して再検査する。関連が残る項目、最後の項目を消すと仕様や集合の識別子、名前、複数集合や対応関係を失う場合は削除を拒否。関連のある単一プロセス直下でも項目追加・属性編集が可能。工程移動などの制限は維持した。スキーマ・依存変更なし。
- design プラグイン有効の Claude をバックグラウンドで起動し /design:design-critique に架空例を相談。Canvas による視覚共有は利用できず文章での助言。F2、Esc、元の行への復帰、未設定の明示、削除不可の理由表示を採用。ダブルクリックや行ごとの取消は追加せず、確認と作図画面の履歴で扱う。
- flow_view は F7 の一覧で「編集」または F2 を押し、3行から一つ選ぶ。種類の3択をストア管理と共通化。Tab でボタンへ移動し Enter で決定する。未接続項目を削除するときは対象を明示し初期選択はキャンセル。確定時にも選択、項目の内容、保存状態を照合する。削除後は次の行、末尾なら直前、空なら追加可能時に追加へ移る。

## 試行と検証

BelowNormal、ビルドと試験は各1並列。D:/NeNeFlow/outputs/400-parameter-fields/ に記録。

1. `cargo test --locked -p flow_edit --lib -- parameters:: associations::` で7件成功。複数の所属、任意と実行中指定、対応集合参照、状態 ID 保持、最後の1件、接続後の同名項目、他工程、読取専用、同値と再実行を確認。Clippy で試験2件の長さと複雑度の指摘があり分割し、2件の再試験と静的検査に成功した。
2. `cargo test --locked -p flow_view --lib -- parameter_panel modal:: action:: accessible:: store_picker language::` は既存32件成功。静的検査で画面の配置・操作可否・起動・確定表示・アクセシブル名の処理を整理。属性画面で Insert による誤操作を防ぎ、新規試験の借用競合を修正し35件成功。見直しで、外部由来の空白だけの項目名をそのまま確定すると省略に変わるのを防止。追加試験を含む parameter_panel::tests::fields 4件成功。対象の画面試験は重複を除き36件。12言語で3択の読み上げ用ラベルと役割を照合。
3. `cargo fmt`（flow_domain・flow_edit・flow_view）、各対象の `cargo clippy --locked -p … --no-deps --tests -- -D warnings`、`python -B eng/conformance.py`（違反例32件）成功。描画用に `cargo build --locked -p flow_app --bin flow_app --message-format=json` 成功。
4. preview.rs から Editor・Controls・EditSession にキー、押下・解放座標を渡し、白紙から通常・ユーザー・手動タスクを作図。入出力をオブジェクトとストアに結び、入力の名前・状態名・集合、出力の単体を指定。出力を追加して削除を中止・確定し、6手を取消・再実行。関連線は一致、比較は TaskIo 1件、配置・データ・確認待ち各0。別名保存、再開後の指定解除と取消、原本バイト列の不変、印刷 HTML の工程名と開いた矢印2本を照合。
5. Direct2D オフスクリーンで日本語1180×720の属性と削除不可理由、700×590の種類、英語960×640の150%表示の削除確認、ドイツ語680×420の項目一覧を確認。下限未満での左パレットの密集は既知の制約。日本語画像2点はハッシュ照合して収載。描画・外部往復後の空白名保持の変更は対象試験で確認した。
6. verify.mjs と verify.rs を使用。試験補助の未使用変数 set に警告1件。bpmn-moddle の4図の読込警告は0。項目名・状態・集合指定、削除後の出力集合、関連の両端と DI を照合。外部再保存で出力の明示 false が4図とも省略された。Flow の保存では明示を復元し、比較は省略と false を同値に扱い差分0。再開後の状態変更、接続中の削除拒否、取消も確認。変更前後と外部再保存各4図、計12件が .NET XmlSchemaSet と BPMN20.xsd に適合。台帳に変更前の版を登録、変更後を下書きから発行、旧版を下書きに復元、バックアップから別台帳を復旧し記録とバイト列が一致。

入出力集合の指定・編集、型、変換・代入、端点と経路の再編集は残る。実ウィンドウでの物理キー・IME・読み上げ・実機印刷、話者確認は未実施。必須検査と統合結果は PR と親 Issue に記録する。
