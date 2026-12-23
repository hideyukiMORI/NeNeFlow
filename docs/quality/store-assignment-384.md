# ストア宣言を作成して共有する

2026-12-23 JST　[#384](https://github.com/hideyukiMORI/NeNeFlow/issues/384) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0177](../adr/0177-store-assignment.md) · [画面例](../design/StorePicker-384.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-037・049・109・119・120・124・125、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #383](https://github.com/hideyukiMORI/NeNeFlow/pull/383) の 0334f6b。手元609件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51245053794) 成功、#382 終了と main 同期後、試験用実行物と生画像を整理。

## 変更と試行

- flow_domain の Edit と Process で新規宣言と割当を一操作にまとめ、既存宣言への割当・変更・解除を追加。flow_edit は文書内の全 ID と取り消し済みの採番を尊重。同じ割当は履歴を増やさない。プロセス前後の宣言、参照名、状態、配置と別の参照を維持。空白名の新規作成、異種・不明の ID、読取専用や改名限定での変更を拒否。スキーマ・保存形式・依存関係は変更なし。
- flow_view に F4 の割当先選択と F5 の新規作成を追加。データオブジェクトでは F4 は引き続き集合指定。既存ストアがなければ選択を無効にし、新規作成から利用。候補は3行ごとに表示。上下キー、Home・End、Page Up・Down、マウスの行とページ送りに対応。現在の割当先はチェック印、選択中の候補は背景色と左線。未設定を確定すると宣言を残して解除。モーダル中は図を操作させない。12言語とアクセシビリティのラベルを追加。
- Claude に /design の視覚共有を説明し design:design-critique を適用。Canvas は利用できず文章の助言を得た。参照 ID、同名候補の名称と ID の2行表示、確定操作、解除、取消を反映。同名は許可し ID で区別。重複警告は設けていない。
- 編集6件と Clippy 成功。表示の初回は short_text の可視範囲でコンパイル不可。共用後に可視判定の複雑度とラベル・入力・描画の長さで計5件指摘。役割ごとに分けて既存の改行処理を共用。Clippy 成功。選択・取消、異種の宣言除外、ページ境界、モーダル、言語、アクセスキーと操作範囲を含む33件、規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/384-store-assignment/ の preview.rs で Editor と EditSession を接続し白紙に受領台帳と確認用の2参照を配置。同名「申請管理」の宣言2つを別々に作成後、2番目の参照を1番目の宣言に変更。データ差分1、配置0、宣言列一致。取消・再実行、解除・取消、別名保存、原本のバイト一致、再読込・新規採番 DataStore_3 と取消、印刷 HTML の「受領台帳 [受付済]」と「確認用」を検証。
- Direct2D で日本語1180×720・700×590、英語960×640の150%を確認。長い ID の先頭だけが残る問題を見直し、末尾も残す既存の省略処理に変更。short_text の可視範囲を戻した。F5 試験も加えて対象7件、Clippy、規約検査と3条件の再描画成功。画面例は final-full.png。極端に長い ID の途中は省略される。
- verify.rs で同じ参照先を共有する図にタスクを追加し、別のストアへの割当後の版を現行版に変更、旧版から下書きを復元。バックアップから新規台帳に復元し、現行版、旧版・下書き、再読込と台帳のバイト一致を確認。改名限定の外部図で作成・解除を拒否。verify.mjs で同名独立、共有、解除、追加「承認 & 監査」の4例を bpmn-moddle に渡し、警告なし。再出力4件の再読込・編集再開と取消、宣言・データ一致、比較差分0。XSD は初回6件、外部検証後12件、最終18ファイルすべて成功。
- 実キー、IME、実プリンタ、全言語の目視・読み上げと台帳の実画面操作は未確認。宣言の改名・削除、容量・型、データ関連は別途。必須検査と統合は #384 の PR に記録。

## 検証コマンド

単一ジョブ、試験スレッド1、通常より低い優先度。ビルド出力を使い D 側に rustc で試験用実行物を作成。XSD は XmlSchemaSet と XmlReader を使用。初期の表示用 Clippy は可視範囲、関数分割の前後で計3回。

```powershell
cargo fmt -p flow_domain -p flow_edit
cargo test --locked -p flow_edit --lib -- store_reference_ store_assignment_
cargo clippy --locked -p flow_domain -p flow_edit --no-deps --tests -- -D warnings
cargo fmt -p flow_view
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- store_picker store_assignment_ store_reference_ modal:: language:: accessible:: data_properties_ tool:: canvas_text:: editor::keyboard action::
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
.\preview.exe ja-JP full.bgra 100 1180 720 ja-JP
.\preview.exe ja-JP compact.bgra 100 700 590 ja-JP
.\preview.exe en-US scaled.bgra 150 960 640 en-US
.\verify.exe
node verify.mjs
.\verify.exe back
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- store_picker store_assignment_ data_tool_key_ abbreviated_conditions_ property_caption_
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
.\preview.exe ja-JP final-full.bgra 100 1180 720 ja-JP
.\preview.exe ja-JP final-compact.bgra 100 700 590 ja-JP
.\preview.exe en-US final-scaled.bgra 150 960 640 en-US
```
