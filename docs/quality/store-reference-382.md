# データストア参照の作図と編集

2026-12-23 JST　[#382](https://github.com/hideyukiMORI/NeNeFlow/issues/382) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0176](../adr/0176-store-reference.md) · [画面例](../design/DataStore-382.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-037・049・109・119〜124、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #381](https://github.com/hideyukiMORI/NeNeFlow/pull/381) の e6595b2。手元605件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51242170830) 成功、#380 終了・main 同期と一時実行物・生画像整理済み。

## 作図と制約

- flow_domain の Edit::PlaceStore と Process で参照先未指定のストア参照を配置する。flow_edit はオブジェクトと同じ DataReference の採番を使う。工程・順序フローと区別し、サブプロセスへの誤配置や集合指定を拒否。従来のデータ編集制限を共用。参照先のあるストアの場合は同一文書の宣言に解決できることを確認する。改名・状態名・移動・削除は参照だけに作用し、定義を変えない。スキーマ・依存関係の変更なし。
- flow_view の B キーと円柱をパレットに追加。12言語の操作名とキー案内を更新。図形とラベルの選択、前後の巡回、ドラッグ、F2 と F3 をデータオブジェクトと共用。ストア上では集合欄を隠し、参照先 ID か未設定を示す。Claude の design プラグインに /design の視覚共有を説明。design:design-critique の文章による助言を得た。Canvas は未使用。書類と円柱の輪郭による区別、隣接配置、参照先を入力欄と区別する提案を反映。
- 編集10件成功。試験の長さ・複雑度の指摘を受け、採番確認と共有ストア準備を分離。再検証2件成功後も複雑度11のため制約の試験を独立。未指定ストアの保護試験を、有効な参照の状態変更と集合禁止、異種参照の変更禁止に更新。編集6件・画面23件成功。操作試験の複雑度14と記号描画61行の指摘に対応し、移動・巡回試験を分離。アイコンは画面・印刷と輪郭を共用。対象4件、Clippy、規約検査（負例32件）成功。

## 相互運用と台帳

- D:/NeNeFlow/outputs/382-store-reference/ で実施。preview.rs で Editor と EditSession を接続。白紙に受領台帳を配置、移動・改名して原本を保存。状態名の設定・取消・変更・解除と取消、削除・取消・再実行・取消、再選択、別名保存、原本のバイト一致と再読込後の編集を確認。初期図からの差分はデータ1、配置1。状態だけの差分はデータ1、配置0。印刷 HTML の「申請台帳 [確認中]」とラベルの選択を検証。Direct2D 日本語1180×720と700×590、英語960×640の150%で確認。外部図も合わせて XSD 7件成功。
- [既存の配送図](../../crates/flow_storage/fixtures/store-refs.bpmn)の Archive_1 で参照名「配送記録」と参照先 Archive の区別を確認。verify.rs で参照名「配送 & 返品」、状態「処理済」、移動量 (40, 30) を適用。データ1、配置1。保存・再読込一致。参照を削除した図でも定義「配送データベース」を維持。元ファイルはバイト一致。
- 試験用台帳に配送図を登録して変更後の下書きを現行版にし、旧版を下書きへ復元。白紙からのストア参照、タスク、状態付き集合の図を2業務目として登録。バックアップから新規台帳に復元し、全業務と履歴・下書き、再読込結果、元台帳と復元ファイルのバイト一致を確認。データのみの図は台帳登録に必要な工程を持たない。
- verify.mjs の bpmn-moddle 再保存は未設定の状態なし・ありの2件成功後、元の図形 ID 固定の試験が停止。保存時に再生成される図形 ID の代わりに bpmnElement で探し、明示ラベルの移動先 (755, 368) を確認。編集後と削除後の残り2件も成功。警告なし。4件とも再取込・編集再開可、宣言・データ一致、差分0。全13件が BPMN20.xsd に適合。
- 実キー、IME、実プリンタ、全言語の目視、台帳の実画面操作は未確認。新規ストア宣言と割当、容量・型、データ関連は別途。必須検査と統合は #382 に紐づく PR で記録。

## 検証コマンド

単一ジョブ、試験スレッド1、通常より低い優先度。ビルド出力を使い D 側に rustc で試験用実行物を作成。XSD は XmlSchemaSet と XmlReader を使用。

```powershell
cargo fmt -p flow_domain -p flow_edit
cargo test --locked -p flow_edit --lib -- store_reference_ data_authoring_ data_properties_
cargo clippy --locked -p flow_domain -p flow_edit --no-deps --tests -- -D warnings
cargo fmt -p flow_edit
cargo test --locked -p flow_edit --lib -- store_reference_
cargo clippy --locked -p flow_edit --no-deps --tests -- -D warnings
cargo fmt -p flow_edit -p flow_view
cargo test --locked -p flow_edit -p flow_view --lib --no-fail-fast -- store_reference_ data_tool_ data_properties_ data_state_ tool:: canvas_text:: editor::keyboard
cargo clippy --locked -p flow_edit -p flow_view --no-deps --tests -- -D warnings
cargo fmt -p flow_edit -p flow_view
cargo test --locked -p flow_view --lib --no-fail-fast -- store_reference_tool_ data_state_ data_collection_
cargo clippy --locked -p flow_edit -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
.\preview.exe ja-JP full.bgra 100 1180 720 ja-JP
.\preview.exe ja-JP compact.bgra 100 700 590 ja-JP
.\preview.exe en-US scaled.bgra 150 960 640 en-US
.\verify.exe
node verify.mjs
node verify.mjs linked deleted
.\verify.exe back
```
