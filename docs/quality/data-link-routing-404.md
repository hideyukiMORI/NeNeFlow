# データ関連の線の選択、折れ点と受渡先の編集

2026-12-23 JST　[#404](https://github.com/hideyukiMORI/NeNeFlow/issues/404) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0187](../adr/0187-data-link-routing.md) · [選択](../design/DataRoute-404.png) · [確認](../design/DataReconnect-404.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・112〜118・130〜135、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #403](https://github.com/hideyukiMORI/NeNeFlow/pull/403) の 1a0876a。手元670件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51283278583) が成功し main 同期済み。

## 編集範囲

- flow_domain と flow_edit で Edit::SetBends をデータ関連にも適用。端点を含む配置、方向、図形参照の指定、意味と平面それぞれの順序を調査。Process の経路計算と履歴を共有し、他の図形や順序フローの編集制限は保つ。連続する同一点、始終点の一致、付け先同士の重なりと端点の図形に隠れる折れ点を拒否する。
- Edit::ReconnectData は明示した片端だけを変更。項目変更時は経路を保持し、参照変更時は折れ点を保ち図形の辺に再接続する。項目を省略した外部出力線もあり、図上で線を指定できるようにした。既存の入出力項目別の一覧に架空の項目は作らない。
- flow_view では選択中の線を優先して検出し、実線の四角と点の番号を表示。接続済み一覧の G、作図画面の Ins・End・矢印・Del、F7 での変更先の確認を追加。12言語の表示と操作名を更新。確認中に対象が変わると確定しない。依存・保存形式の変更なし。

## 試行と検証

1. Claude で design プラグインを有効にして架空の図で設計相談。Canvas の視覚共有は使えず文章で受領。ID による一覧選択、線の強調、折れ点の四角、変更前後の確認を反映。ドラッグでの追加は既存の順序フローに合わせた。
2. 初回の編集テストで一時 ID の借用期間が不足し、変数に保持。Clippy の行数・引数超過5件を表示と判定の分離で解消。追加テストの複雑さ超過2件は操作別に分割。最初の実描画では Insert で追加した点がタスクに隠れた。端点図形内を拒否し反対側と中点も試すよう変更。F2 の案内を F7 に修正し再描画。二点と矢印の表示を確認。
3. 低優先度、ビルド・試験各1並列。cargo test --locked -p flow_edit associations は6件、cargo test --locked -p flow_view parameter_panel は21件合格。修正後に編集6件と画面の parameter_panel::tests::links 6件を再確認。重複線、別タスク・逆方向、読取専用、選択、プレビュー、個別削除と全解除、取消・再実行を含む。対象3クレートの cargo fmt、cargo clippy --all-targets --locked -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。
4. D:/NeNeFlow/outputs/404-data-link-routing で一時ドライバを rustc で組み立て、Editor・Controls・EditSession と Direct2D を使用。白紙から通常・ユーザー・手動タスク、同名のデータオブジェクトとストア、入力2項目と出力1項目を作成。出力、入力の順で接続。入力にドラッグとキーで二点を置き、項目を Parameter_1 から Parameter_3 に変更。出力を DataReference_2 から DataReference_1 に変え一点を追加。配置だけの比較は配置1・受渡先0、項目だけなら配置0・受渡先1、全体で配置2・受渡先2・保留0。取消と再実行、別名保存と再開、元のバイト、印刷 HTML の点線矢印2本を確認。日本語1180×720と700×590、英語960×640の150%、ドイツ語680×420の最小未満で描画。
5. 4図を bpmn-moddle で読み、入力4点・出力3点、両端の ID と図形参照を確認。警告0。再保存した4図の再読込は全て Import、差分0。再編集・別名保存後も外部原本が一致。重複入力線 Extra と DI の片側省略、送出項目のない出力線を含む取込図を別に作成し、対象線だけの経路編集と付け替え後に省略、他の線、平面順、再開、原本を照合。最終4図の前後・外部往復・再編集と重複図の前後、計18ファイルが BPMN20.xsd 検証に合格。台帳の初版登録、編集版の下書きと確定、旧版の復元、バックアップ復元後の再開とファイルのバイト一致を確認。

OS の実キー・マウス入力、実機印刷、全言語の目視は未確認。第三の図形を避ける自動経路探索は行わない。タスクをまたぐ移管、変換、複数ソース、型、他の作図対象は残る。必須検査・Ready 後の CI・統合結果は #404 の PR と親の履歴で追跡する。
