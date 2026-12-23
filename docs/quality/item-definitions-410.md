# データの型定義と同じ文書内の型参照

2026-12-23 JST　[#410](https://github.com/hideyukiMORI/NeNeFlow/issues/410) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0190](../adr/0190-item-definitions.md) · [対象図](../../crates/flow_storage/fixtures/item-types.bpmn) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・111〜123・128〜138、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #409](https://github.com/hideyukiMORI/NeNeFlow/pull/409) の 75b613c。手元690件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51297011249) が成功し main 同期済み。

## 調査と変更

- [OMG BPMN 2.0.2 表8.47](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=120)、[データオブジェクト](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=235)、[入力](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=244)、[出力](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=246)と Semantic.xsd を照合した。型の情報・物理の区分、単体・集合の指定は省略と明示を保存し、比較では省略を情報・単体とする。
- flow_domain で型の ID を採番から除外し、各要素の指定を直接保持。プロセスの前後にある宣言を集め、全参照と集合指定の一致を検査。型を持つデータオブジェクトは最後の参照の削除時にも残す。flow_storage の QName 解決、解析、出力と再解析を拡張。文書外の型を取得しない。依存追加と独自形式の変更なし。
- flow_review は型の区分・集合指定と個別の割当を別に比較。既存のデータ、ストア定義、入出力仕様、プロパティの差分に型 ID を記載。flow_view はプロパティを入出力項目と同じ形式で扱う際も指定を保持。印刷と配置に型の図形は増えない。

## 試行と検証

1. Clippy の行数・複雑さの超過を受け、ルートの ID 列挙と入出力項目の読み取りを分離した。表示範囲のテストで未指定の型の初期化漏れを修正。対象5クレートの cargo fmt、cargo clippy --all-targets --locked -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。低優先度・各1並列で実施。
2. cargo test --locked -p flow_storage item_types の初回4件が成功。7種類の要素で前方参照、同一名前空間の接頭辞、0・1、採番、改名後の再開を検査。既定値と省略の比較は0件、型の区分変更は定義1件、4か所の参照先変更は定義・データ・入出力仕様・プロパティ各1件。型の重複 ID、未知の区分、別種・未解決・外部参照、structureRef、集合指定の矛盾を保護。既存の data_store_refs、data_collection、data_references、data_links_reject、task_io_、property_state の25件成功。
3. D:/NeNeFlow/outputs/410-item-definitions で対象図から工程と入力の改名、オブジェクトとプロパティの状態名変更を行い、4手の取消・再実行、プロパティ削除と取消、別名保存・再開を確認。印刷 HTML に工程と2参照の名称、矢印2本を確認。台帳の初版、下書き、確定、旧版の復元、バックアップ復元・再開とバイト一致を確認。
4. bpmn-moddle で型の区分・集合、7参照の対象、DI 5要素を照合。再保存で Other の明示 false は省略された。警告0、Flow の再取込は Import で比較差分0。再編集・再開・取消後も原本と外部再保存ファイルのバイト不変。入力、編集、削除、外部往復、再編集の5ファイルが BPMN20.xsd に適合。
5. 最後の同名参照を削除すると型を持つ定義まで消えることを追加テストで再現。状態と同じく独自の型指定がある場合は定義を保護し、再開まで確認した。修正後の item_types は5件、flow_edit tests::data は21件成功。比較の対象説明で既存の定義一覧の表記を保ち、definition と item_types の計19件成功。件数は実行単位で重複を含む。差分取得時にパスの短縮記法が作業ディレクトリ名まで置換したため、通常の git diff で再確認した。

型の新規作成と割当の操作、型だけを残す外部図、外部構造、実機印刷は未確認または未対応。画面から型に反する単体・集合の指定を試みても編集層で拒否される。必須検査、Ready 後の CI と統合結果は #410 の PR と親の履歴で追跡する。
