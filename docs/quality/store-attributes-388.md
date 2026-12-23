# ストアの容量、無制限指定、宣言の状態

2026-12-23 JST　[#388](https://github.com/hideyukiMORI/NeNeFlow/issues/388) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0179](../adr/0179-store-attributes.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・049・109・119・120・125〜127、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #387](https://github.com/hideyukiMORI/NeNeFlow/pull/387) の 31b586d。手元625件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51251983408) 成功、#386 終了、main 同期と試験用実行物・生画像の整理を確認。

## 変更と根拠

[OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=238) の DataStore 属性表は isUnlimited の既定を false、検証に使う Semantic.xsd の tDataStore は true とする。省略時に値を補わない。true と併記した容量は制約として適用されないが、明示した情報として保持する。

- flow_domain に StoreAttributes、StoreField、Edit::SetStoreAttribute を追加し、flow_edit の履歴に統合。容量は符号と十進数字を検証し、整数として同値の入力を正規化。無制限の指定と状態名を別々に編集・解除。DataState の改名を参照と共通化、状態 ID も文書内の採番で予約する。
- flow_storage で dataStore 直下に dataState を一つ許す。従来拒否していた整数と単一の状態を正常系へ移し、小数・不明な真偽値・型未解決・複数状態・位置違い・ID 衝突を保護。1 と 0 は既存の真偽値正規化を使用。XSD と依存関係は変更なし。
- flow_review はデータストアの変更を共通定義一件として識別し、名称に加え容量、無制限指定、状態 ID と名称を表示。flow_view の一覧は既存の宣言名と ID を引き続き利用。図形ラベル・印刷には参照自身の状態を使う。

## 試行と結果

他のセッションに配慮して BelowNormal、ビルドと試験の並列度は各1。追加作業コピーなし。試験材料は D:/NeNeFlow/outputs/388-store-attributes/ に保存。

- 共通定義の読込が Clippy の60行制限に対し73行、初回分離後も61行。対象の判定も含めてストアの読込を分けた。対象5パッケージの cargo fmt、cargo clippy --locked（--no-deps --tests -- -D warnings）、python -B eng/conformance.py（陰性32件を含む）成功。
- `cargo test --locked -p flow_domain -p flow_edit -p flow_storage -p flow_view --lib --no-fail-fast -- store_integer store_attributes_ store_management_ data_store_ data_state_ definition_review_calls_and_store store_picker store_reference_ data_properties_` でドメイン1、編集10、入出力・比較10、画面と印刷14の35件成功。状態 ID の保持と採番、プロセス前後の宣言と位置違いの2件を追加し、整形した大整数の試験と合わせて3件成功。対象2パッケージの Clippy と規約の再照合も成功。
- 白紙にタスクとストア参照、宣言を作成。宣言の状態「共有 & 保存」と参照の状態「確認済」を別々に設定。下表の各図を保存し、再開時のモデルと原本バイト列が一致。印刷 HTML に「参照 [確認済]」を確認し、宣言の状態が参照ラベルに混ざらないことを確認。有限版を台帳に登録、無制限版を下書き保存して版確定、旧版から下書き復元。別台帳にバックアップ復旧し、現行版・下書き・全項目とファイル内容が一致。

### 相互運用の境界

bpmn-moddle の読込は各例で警告なし。再保存した XML を Flow で別名取込し、元の Flow 文書と比較。さらに System.Xml.XmlDocument で各原本を再出力して独立に確認した。両経路で再編集と取消に成功。原本5件と再出力10件は BPMN20.xsd 検証に合格。

| 原本 | bpmn-moddle 再出力との差分 | .NET XML 再出力との差分 |
| --- | --- | --- |
| 容量・無制限指定なし | 0 | 0 |
| 42、false | 0 | 0 |
| 42、true | 1。明示した true が省略された | 0 |
| 9007199254740993、false | 1。9007199254740992 に変化 | 0 |
| 容量・状態を解除、false | 0 | 0 |

外部再保存で情報が変化した2件は無損失の往復に数えない。いずれも共通定義の差分として検出し、参照データは一致した。XSD 合格だけでは値の一致を保証しない。外部ツールでの再編集時は元ファイルを残して比較する。

## 引き継ぎ

属性の画面入力、itemSubjectRef の型解決、データ関連の作図などは残る。実行時の容量検査や実ストア接続は行わない。Draft 後の必須検査と CI、main 統合は PR と親 Issue に追記する。PM 全体は未達、申請・公開なし。
