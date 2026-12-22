# #233　業務ルールタスクの取込と改名

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/233)・[ADR 0158](../adr/0158-business-rule.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-106、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- [OMG BPMN 2.0.2 図10.19・表10.11](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=192)、取得済み Semantic.xsd の tBusinessRuleTask と tImplementation を確認。検索で PowerShell の波括弧が構文エラーになり対象を列挙。PDF 画面抽出はデータが得られず本文で確認。非表示の Claude /design に Canvas での標準記号の縮小助言を依頼したが週間上限（翌1時まで）で未取得。
- flow_domain と flow_storage に種類と実装指定を追加。既定の ##unspecified は明示したときだけ再出力し、省略との差を数えない。##WebService と英字開始のスキーム・空でない後続部分を持つ空白なしの指定を保存。URI の完全な妥当性は判定しない。相対参照・拡張等は外部一致検査で保護。flow_edit の ID、flow_review の種別と実装方式の確認待ち、flow_view の画面・印刷共通の表記号、12言語の種類表示を追加。
- 負例の文字列区切りが ##Other と衝突し fmt 失敗。修正後、関連16件（編集2、保存10、画面4）、Clippy、規約検査（負例32件）成功。名称、既定経路・条件、種類の変更、未対応属性、実装方式の明示と比較、印刷用文字幅を検証。
- D:/NeNeFlow/outputs/233-business-rule/ の verify.rs と verify.mjs で「値引率を決定」を3種の指定で読込・改名。上書き拒否、取消・再実行、別名保存、再開、印刷HTML、外部再保存後差分0、BPMN20.xsd 検証9件成功。Direct2D の full.png（1200×794）、compact.png（680×420）、scaled.png（英語830×580、150%）で表と名称の分離・プロパティの表示を目視。英語の狭いパレットで既存ゲートウェイ名は省略表示。新規作図、実装指定の画面編集、実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo check --locked -p flow_app
cargo fmt -p flow_edit -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_view -p flow_edit -p flow_review --lib --no-fail-fast -- business_rule_ typed_tasks_ manual_task_ activity_default_ task_type every_language_ task_kind task_name
cargo build --locked -p flow_app --bin flow_app
```
