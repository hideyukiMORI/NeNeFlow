# NeNe Flow で描ける BPMN

2026-12-23　[公開版 v1.0.0](https://github.com/hideyukiMORI/NeNeFlow/releases/tag/v1.0.0) と開発版（#123〜240、[#361 の進捗](quality/process-modeling-206.md)）を区別する。

初回 Store 申請の目標と残る検証は [Process Modeling 受入表](quality/process-modeling-206.md) にまとめる。

**BPMN 全体には未対応。** 1つの業務を担当別に分け、作業と判断を描ける。v1.0.0 で置ける工程は開始、終了、汎用タスク、排他の4種類。開発版では並列、包含、ユーザータスク、サービスタスク、手作業タスク、送信タスク、受信タスクを加え、埋め込みサブプロセスまで12種類。レーン、プールと接続線はこの数に含まない。複数の内部プロセスや例外処理などには制約がある。

## 外部の図を業務台帳で使う

「別名保存」の案内が出る図は、原本を残して編集できる。業務一覧からの初版登録はその時点の図を第1版に確定する操作。改訂中は現行版と下書きを区別し、改訂理由を記録して確定した後、担当と手順書の引継ぎ先を確認する。「読取専用」の図では台帳登録、編集保存、印刷を行えない。

[購買申請と公開図での確認結果](quality/external-ledger-198.md)　[次版の検証方針と利用者に確認したいこと](quality/next-release-198.md)

開発版の比較表には、同一由来を確認した図で、対応する工程の所属レーンまたはその親の名前・ID が変わると「工程の所属レーン」が出る。配置を除いても残る。個人の交代や空レーンの差は判定しない。[承認工程の比較例](quality/lane-review-199.md)・[親部署が変わる例](quality/parent-review-200.md)

プロセスや工程、経路に付けた説明文も記載順に比較する。例えば条件式が変わらなくても「税込」から「税抜」への改訂を確認できる。[購買図での変更表](quality/documentation-review-201.md)

図上に書いた注釈の本文、どの工程とどの注釈を結んでいるかも変更表で確認できる。比較用の縮小図では注釈と点線の位置は示さない。[出荷図の取扱指示の改訂](quality/annotation-review-202.md)

## 出荷準備をひとまとまりにする

[出荷準備の図](../crates/flow_storage/fixtures/subprocess.bpmn)を開き、枠の上辺を選ぶ。0 キーまたはプロパティの「展開・折りたたみ」で内訳を開閉する。折りたたむと内訳が隠れ、枠の下に小さな「＋」が現れる。枠の大きさと内部の座標は維持する。

![検品と送り状発行を含む出荷準備](design/SubProcess-127.png)

新規作図では 9 キーで先に枠を置く。次に枠内に収まる位置に開始・タスク・終了を置き、C で内部を結ぶ。外の工程からは枠へ接続する。枠の移動や削除は内訳にも及び、まとめて取り消せる。移動操作での所属変更には未対応。[折りたたみ時の画面](design/SubProcess-folded-127.png)・[試験記録](quality/subprocess-127.md)。

## 社外との送受信を描く

[注文と集荷の図](../crates/flow_storage/fixtures/messages.bpmn)では取引先から受け取る注文書と配送会社に送る集荷依頼を破線で示す。8 キーで外部プールを置き、C で送信元から受信先へ接続する。線を選び F2 で受け渡す内容を入力できる。白丸が送信元、開いた矢印が受信先。内部の実線は作業の順序を示す。[試験記録](quality/message-flows-126.md)。

![取引先からの注文書と配送会社への集荷依頼](design/Messages-126.png)

## 人が行う承認と自動照会を描き分ける

開発版で[タスク3種を使った出荷図](../crates/flow_storage/fixtures/task-shipping.bpmn)を開く。上側はサービスで在庫を照会し、下側は担当者がアプリで与信を承認する。両方が終わってから行う出荷には、処理方法を特定しない汎用タスクを使っている。

![歯車の在庫照会と人のマークの与信承認が並ぶ画面](design/Tasks-124.png)

| キー | 作図ツール | 図の見分け方 | XML |
| --- | --- | --- | --- |
| 2 | タスク | 角丸の矩形 | task |
| 6 | ユーザータスク | 左上に人 | userTask |
| 7 | サービスタスク | 左上に歯車 | serviceTask |
| M | 手作業タスク | 左上に手 | manualTask |
| S | 送信タスク | 左上に塗りつぶした封筒 | sendTask |
| R | 受信タスク | 左上に輪郭の封筒 | receiveTask |

キーを選び、矢印で位置を決めて Enter を押す。名称を入力し Enter で配置する。どれも F2 で改名できる。種類は配置時に選ぶ。アプリを介さずに行う作業には手作業タスクを使う。[箱詰めの例](../crates/flow_storage/fixtures/manual-shipping.bpmn)では在庫照会と与信承認のあとに手で商品を箱に詰める。[設計判断](adr/0051-task-types.md)・[試験記録](quality/task-types-124.md)。

## 2つの確認から出荷まで

[出荷図を開く](../crates/flow_storage/fixtures/parallel-shipping.bpmn)には開発版を使う。左の＋で在庫確認と与信確認の両方に進み、右の＋で両方が終わるのを待ってから出荷する。片方だけを選ぶ場合は×の排他分岐を使う。片方しか進まない経路を＋で待つと、もう一方の到着を待ち続ける可能性がある。Flow は図の実行や行き詰まりの検出を行わない。

![在庫確認と与信確認を並行して行う出荷図](design/Parallel-123.png)

1. 作図ツールの「並列分岐・合流」またはキー 5 を選び、クリックまたは Enter で配置する。F2 で名前を付けられる。
2. 「接続」または選択枠の接点で、前後の工程とつなぐ。分岐と合流に同じ記号を使う。並列から出る線はすべて進むので、条件・既定経路・優先順は付けない。
3. 別名保存して開き直す。例では工程7件と経路7件、2つの＋と上下の折れ点が残る。印刷プレビューでも＋を用いる。比較で同じ ID の×と＋は種別違いとして確認を求める。

根拠は [OMG BPMN 2.0.2 §10.6.4](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=322) と [§13.4.1](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=464)。[設計判断](adr/0050-parallel-gateway.md)・[試験記録](quality/parallel-123.md)。

## 業務を記述する基本記法

[OMG BPMN 2.0.2 §2.2 表2.1](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=33) の Descriptive に沿って整理した。「可」は Flow で作図・保存・再開できる範囲を示す。表に挙がる全属性や他ツールの全表現を実装したという意味はない。Descriptive への準拠も未達。

| 記法 | v1.0.0 | 開発版 | 編集できる内容と制約 |
| --- | --- | --- | --- |
| 参加者・プール | 未対応 | 一部 | 内部1プロセスの外枠は自動または取込時の明示位置。レーンなしの場合は内部枠の縦向き指定も保持。縦レーンは閲覧のみ。外部参加者は空のプール。[プロセス名と内部プール名の比較](quality/process-names-204.md) |
| レーン | 一部 | 一部 | 左端と幅が揃った横レーン。高さは個別。担当名・所属・並べ替えに対応。単一の親と子の2階層は保持。階層の新規作成・増減は未対応。[単層の縦レーン](../crates/flow_storage/fixtures/vertical-lanes.bpmn)・[横の親子と独立行](../crates/flow_storage/fixtures/sibling-lanes.bpmn)・[縦の親子と独立列](../crates/flow_storage/fixtures/vertical-children.bpmn)は閲覧のみ |
| 順序フロー | 可 | 可 | ID、名称、始点・終点、折れ点。単一プロセス内。開発版では[既定の斜線と活動の条件記号](quality/sequence-markers-208.md)を表示し、[活動からの既定経路](quality/activity-defaults-210.md)も設定・解除できる |
| 複数プロセス | 未対応 | 一部 | [受付と現場の図](../crates/flow_storage/fixtures/partners.bpmn)。単一の協調図で各工程と[内部プールの名前・所属](quality/pool-labels-221.md)を区別。[横レーン集合1組](../crates/flow_storage/fixtures/lane-scope.bpmn)を所有プロセスごとに照合。単層の縦レーンは複数集合も閲覧可。同一由来、同じ協調図 ID・プロセス集合・共通要素の所属を確認して読取専用で比較。[変更表の例](quality/collaboration-comparison-203.md)。[空プロセス間の通信図](quality/pool-roundtrip-220.md)は改名・移動・経路変更・別名保存が可能。[白紙から内部プールと通信線を作成・追加](quality/internal-pools-434.md)。各プール内への工程の追加は未対応。[各内部プールの縦横指定](quality/pool-orientation-222.md)を個別に保持。開始・終了・タスクと順序線を含む対応図は[名称変更・別名保存](quality/partner-tasks-223.md)が可能。[排他・包含・並列も保持](quality/partner-gateways-224.md) |
| メッセージフロー | 未対応 | 一部 | 外部プールとタスク間、[外部から中間メッセージ受信へ](quality/message-catch-415.md)、異なる外部プール間。複数プロセス間は担当の異なる送受信タスク間などの通信を改名・別名保存できる例がある。[通信線の messageRef](quality/message-flow-ref-229.md) を保持し参照先を比較。通信は実行しない |
| 排他ゲートウェイ | 可 | 可 | ×。外部図の明示的な非表示も保持。条件、既定経路、送出順を扱う |
| [包含ゲートウェイ](quality/inclusive-authoring-207.md) | 未対応 | 可 | I キーで円印を配置。複数の条件と既定経路を設定し、取込時の送出順と方向を保持 |
| 並列ゲートウェイ | 未対応 | 可 | ＋。ID、名称、接続と配置を保持 |
| イベントベースゲートウェイ | 未対応 | 一部 | 非開始の排他制御。中間メッセージ受信か受信タスクにタイマーを組み合わせる。[取引先からの返信と期限](quality/partner-waits-228.md)を含む |
| 汎用タスク | 可 | 可 | 名称を付けて配置。担当者の手順書は Flow の業務管理情報 |
| ユーザータスク、サービスタスク | 未対応 | 可 | 名称・種類・接続・配置を保持。[実装方式を保持・比較](quality/task-implementation-234.md)。送受信にも対応。担当候補や operationRef の例は読取専用 |
| 手作業タスク | 未対応 | 可 | 手の記号で区別。新規配置は M。既存の名前省略も保持 |
| 業務ルールタスク | 未対応 | 取込のみ | [実装方式を保持し名称変更](quality/business-rule-233.md)。表の記号で区別。ルールは実行しない |
| スクリプトタスク | 未対応 | 取込のみ | [形式と本文を保持・比較](quality/script-task-235.md)。巻物の記号で区別。実行しない |
| 送信タスク・受信タスク | 未対応 | 一部 | [新規作図は S と R](quality/message-authoring-226.md)。既存図の非起動タスク、同一文書のメッセージ参照と送受信方向を保持 |
| 展開・折りたたみサブプロセス | 未対応 | 一部 | 編集は通常の埋め込み1段と[4種の開始によるイベント起動](quality/event-starts-217.md)の一部。[多段・内部注釈](quality/nested-roundtrip-230.md)を含む対応図は改名・別名保存に限定。通常の1段は同一平面で開閉可能。折りたたみの独立した内訳図1枚は座標と順序を保持し、直接展開は未対応 |
| 呼出アクティビティ | 未対応 | 一部 | [呼出工程の配置と3種の呼出先の作成・変更](quality/call-authoring-414.md)。独立図への移動と編集、文書単位の保存・印刷。 [同じ文書の共通タスク・共通ユーザータスク](../crates/flow_storage/fixtures/global-calls.bpmn)への呼出工程を単一プロセスで編集・保存。[独立した図を持つ別プロセスへの呼出](quality/process-diagrams-418.md)は保存・再開・比較に対応。[協調図で内訳を省略した呼出](../crates/flow_storage/fixtures/calls.bpmn)は閲覧のみ。[先頭の協調図と独立図の併用](quality/collaboration-pages-422.md)は内部参加者1つと外部プールで確認。複数の内部参加者を含む協調図と独立図の混在、実行は未対応 |
| 反復・複数インスタンス | 未対応 | 一部 | [標準反復、逐次・並列](../crates/flow_storage/fixtures/loops.bpmn)を画面と印刷で区別。単純な指定は保存。反復条件や件数、実行、設定変更は未対応 |
| データオブジェクト、データストア参照 | 一部 | 一部 | プロセス直下の[単体・集合の定義と参照](quality/data-collection-238.md)、参照先未指定または[文書内のストア](../crates/flow_storage/fixtures/store-refs.bpmn)を表示・印刷・保持。[共通タスクとストアの定義名を比較](quality/definition-review-236.md)。[データの名称・参照先と配置を比較](quality/data-review-237.md)。[各定義・参照の状態を保存・比較](quality/data-state-372.md)。[各参照の状態名を図示](quality/data-state-label-374.md)。[データオブジェクトの作成・編集API](quality/data-authoring-376.md)。[単体の作図・編集](quality/data-tool-378.md)と[参照の状態名・定義の集合指定](quality/data-properties-380.md)に対応。[ストア参照を作図・編集](quality/store-reference-382.md)。[ストア宣言の作成・割当・共有・解除](quality/store-assignment-384.md)に対応。[宣言名の変更・解除と未使用宣言の削除](quality/store-management-386.md)に対応。[容量・無制限指定と宣言自体の状態](quality/store-attributes-388.md)を保持・比較。[宣言の属性を F6 から編集・解除](quality/store-fields-390.md)。[型の宣言と定義・参照ごとの割当](quality/item-assignments-424.md)に対応 |
| 注釈、関連 | 未対応 | 一部 | プロセス直下のプレーン注釈と工程から注釈への無向関連を表示・印刷・保存する。[サブプロセス内](../crates/flow_storage/fixtures/inner-annotations.bpmn)は親の開閉に連動して閲覧。[単一プロセス直下の作図、本文編集、移動・サイズ変更、関連の作成と解除](quality/annotations-413.md)。入れ子の本文編集と有向関連の作成は未対応 |
| データ関連 | 未対応 | 一部 | [工程・参照先と折れ点を比較](quality/data-link-review-239.md)。[単純な入出力のある図の改名・別名保存と印刷](quality/data-link-import-240.md)。[タスクの入出力項目と集合を保持](quality/task-io-362.md)。[基本入出力仕様を比較](quality/task-io-review-364.md)。[集合内の条件と対応集合を保持・比較](quality/io-rules-366.md)。[入出力項目の状態を保持・比較](quality/io-state-368.md)。[タスク内プロパティの状態を保持・比較](quality/property-state-370.md)。[関連のないタスクの項目を保持し、編集 API で入出力を追加](quality/task-parameters-392.md)。[入出力関連の作成・削除 API](quality/data-associations-394.md)。[入出力項目の一覧と追加](quality/task-io-panel-396.md)。[入出力項目から関連を接続・解除](quality/data-link-panel-398.md)。[関連付きの入出力項目の追加・編集と未接続項目の削除](quality/parameter-fields-400.md)。[入出力集合の作成と編集、任意・実行中と対応先、外部再保存の順序制約](quality/io-sets-402.md)。[関連線の折れ点と受渡先の変更](quality/data-link-routing-404.md)。[タスク内プロパティの作成・編集と方向別の関連、宣言の有無の比較](quality/task-properties-406.md)。[データオブジェクトの複数参照と共有定義の編集](quality/shared-objects-408.md)。[型定義と文書内参照の保存・比較](quality/item-definitions-410.md)。[型の作成・割当・解除](quality/item-assignments-424.md)に対応。外部構造、タスクをまたぐ付け替え、変換、複数ソースは未対応 |
| 境界イベント | 未対応 | 一部 | [H でメッセージ境界を配置・割込変更、F3 で参照を割当](quality/message-boundary-428.md)。 [取り付け先と割込み](../crates/flow_storage/fixtures/boundary.bpmn)。メッセージ、タイマー、エスカレーションを表示。プロセス直下では[横レーンでも取り付け先と移動・保存](quality/boundary-lanes-432.md)。[内側に境界がある図と空のレーン集合](quality/nested-boundaries-231.md)の改名・保存を確認。比較時には[既定値の省略](quality/boundary-defaults-205.md)だけで変更としない |
| 通常の開始・終了イベント | 可 | 可 | 種別指定のない開始・終了。ID と名称を保持 |
| 中間イベント | 未対応 | 一部 | [同じ階層のリンク送出と受信を順序フローから作成](quality/link-pairs-412.md)。[中間メッセージ受信を E で配置し F3 でメッセージを割当](quality/message-catch-415.md)。[中間メッセージ送出も H から作図](quality/message-events-426.md)。 [受信・通知の図](../crates/flow_storage/fixtures/intermediate.bpmn)のようにメッセージ受信・送出と定義なしの送出を編集できる。[同じ文書のメッセージ宣言](../crates/flow_storage/fixtures/message-refs.bpmn)を共有可能。[共通定義4種の名称とコードを比較](quality/trigger-review-232.md) |
| メッセージ開始・終了 | 未対応 | 一部 | [H で選択して配置し F3 で宣言を割当](quality/message-events-426.md)。 [注文書と集荷依頼](../crates/flow_storage/fixtures/message-events.bpmn)。開始は外部から受信し、終了は外部へ送出。中間のメッセージイベントも方向に従い接続 |
| 強制終了 | 未対応 | 取込のみ | [通常終了との対比](../crates/flow_storage/fixtures/terminate.bpmn)。終了の太い円内に塗りつぶした円を表示。定義 ID の省略を区別 |
| タイマー開始・中間受信 | 未対応 | 取込のみ | [毎朝開始して30分待機](../crates/flow_storage/fixtures/timers.bpmn)。定義のみ、日時、期間、周期を識別。式は評価しない |
| 文書化 | 未対応 | 一部 | プロセス、工程、順序フローのプレーンテキストを保持し、対応する説明文を比較。画面での本文編集は未対応 |
| グループ | 未対応 | 一部 | プロセス直下の枠と分類値を表示・印刷・保存。所属変更やグループの新規作図は未対応 |

### 入出力の境界

- [単一の非実行プロセスと一図一平面](adr/0028-bpmn-roundtrip.md)を扱う。図形の矩形と経路の座標を保存する。条件式は本文と言語を保持し、評価しない。
- [明示的な入出力参照のある出荷図](../crates/flow_storage/fixtures/explicit-shipping.bpmn)は #125 で取込・編集・別名保存に対応。記載された方向の参照を接続と照合する。[試験記録](quality/flow-references-125.md)。再現できない属性や構造は読取専用または診断となる。
- [文書属性の付いた出荷図](../crates/flow_storage/fixtures/attributed-shipping.bpmn)は #128 で文書 ID・文書名・出力元・出力元の版・プロセス名を保持する。出力元は入力から引き継ぐ値。作成者や最終編集アプリを証明しない。[外部ライブラリとの相互運用の確認](quality/document-attributes-128.md)。
- [位置を指定したラベルの例](../crates/flow_storage/fixtures/labelled-shipping.bpmn)では開始、終了、排他・並列ゲートウェイと線の名称に BPMNLabel の矩形を使用できる。矩形の中心を基準に表示する。Flow で開いた後に工程を移動するとラベルも動く。線の引き直しは指定位置を維持する。書式や独自属性を含む場合は制限がある。[検証結果](quality/label-bounds-129.md)・[画面](design/LabelBounds-129.png)。
- [図形と経路が交互に並ぶ購買図](../crates/flow_storage/fixtures/mixed-plane.bpmn)は #130 で DI の順序と排他ゲートウェイの明示的なマーカー表示を保持。[試験記録](quality/plane-order-130.md)。
- #131 は #129 のラベルに加えタスクの矩形、BPMNLabelStyle と dc:Font の参照・指定を往復する。任意書体の描画や導入、書式の編集は対象外。[試験記録](quality/label-styles-131.md)。
- #132 で bpmn-js starter の参加者と無名レーンを取り込み、別名保存に対応。[自作例](../crates/flow_storage/fixtures/office.bpmn)。参加者名は枠の上に表示。[試験記録](quality/starter-collaboration-132.md)。
- #133 は取り込んだ工程名の見切れとイベントの円を隠すラベルを調整。原文と保存座標を保持。[試験記録](quality/external-text-133.md)。
- #134 は工程と順序フローの交互宣言に対応。[親子の出荷図](../crates/flow_storage/fixtures/mixed-model.bpmn)を参照。[試験記録](quality/model-order-134.md)。
- #135 は [方向を明示した出荷図](../crates/flow_storage/fixtures/directed-shipping.bpmn) の gatewayDirection、数量1、補償対象外、XML Schema の型言語に対応。矛盾する方向や未対応の値は保護する。[試験記録](quality/gateway-direction-135.md)。
- #136 は [名前空間付き出荷図](../crates/flow_storage/fixtures/qualified-shipping.bpmn) の入出力・図形の参照など同一文書の QName に対応。別文書は取得しない。[試験記録](quality/qualified-refs-136.md)。
- #137 は [説明文付きの購買図](../crates/flow_storage/fixtures/documented-purchase.bpmn) の documentation を保存。CDATA 表記は文字列に変換し、本文は維持する。[試験記録](quality/documentation-137.md)。
- #138 は [矩形なしのラベルを含む受付図](../crates/flow_storage/fixtures/optional-label.bpmn) のように、ラベルの有無、ID、書式、位置をそれぞれ保持。[試験記録](quality/optional-label-138.md)。
- #139 は [非実行の受付図](../crates/flow_storage/fixtures/modeler-office.bpmn) のように Camunda Modeler の実行先名・版を保持する。実行可能文書は編集しない。[試験記録](quality/modeler-attributes-139.md)。
- 高さの違う横レーンを取り込み、各高さと間隔を保って入れ替える。[試験記録](quality/uneven-lanes-140.md)。
- #141 で旧Camunda Modelerの図形参照、レーン集合名、標準型を明示した折れ点に対応。[試験記録](quality/edge-references-141.md)。
- #142 はレーン内の flowNodeRef の順と工程の宣言順を分けて保持する。[試験記録](quality/lane-member-order-142.md)。
- #143 は BPMNLabel 内の 0×0 の位置を移動・保存できる。片辺のみゼロの矩形は未対応。[試験記録](quality/point-labels-143.md)。
- #144 で外部図に元からある無名タスクを編集し、F2 で命名可能。新規作成・改名では名前が必要。[試験記録](quality/unnamed-tasks-144.md)。
- #145 は [手作業の箱詰め図](design/Manual-145.png) を M で作図し、手の記号を画面・印刷で共有。[試験記録](quality/manual-task-145.md)。
- #146 は図面の名前・説明・解像度を保持する。[試験記録](quality/diagram-attributes-146.md)。
- #147 で真偽値属性の 0 / 1 を受理し、保存時は false / true を使用。[試験記録](quality/boolean-attributes-147.md)。
- #148 はレーンの宣言が画面の上下と逆順でも取り込む。公開25例の調査を併記。[試験記録](quality/lane-declaration-order-148.md)。
- #149 は宣言済みの未対応の関連線がある図で、対応部分だけを読み取り専用で表示。[試験記録](quality/association-review-149.md)。
- #150 は工程から注釈への無向関連と本文を図とともに保持する。[試験記録](quality/text-annotations-150.md)。
- #151 はデータオブジェクトの定義と図示する参照を分離し、データストアの記号と共に保存。[試験記録](quality/data-references-151.md)。
- #152 は内部参加者と横レーンが向きを省略する入力で、その有無を保持する。[試験記録](quality/optional-orientation-152.md)。
- #153 は主図に続く独立した内訳図を1枚保持する。[試験記録](quality/subprocess-plane-153.md)。
- #154 はグループと分類値、開閉指定の省略を保持する。[試験記録](quality/groups-154.md)。
- #155 は親1件の childLaneSet と子レーンを保持する。[試験記録](quality/child-lanes-155.md)。
- #156 は複数行名を右欄の幅に合わせ、元の改行を維持する。[試験記録](quality/property-labels-156.md)。
- #157 は中間イベントを取り込み、受信と送出を二重円内の封筒で区別。[画面](design/Events-157.png)・[試験記録](quality/intermediate-events-157.md)。
- #158 は中間イベントの messageRef と分類・メッセージの宣言順を保持。[試験記録](quality/message-refs-158.md)。
- #159 はメッセージ開始と終了を区別し、外部の参加者と方向に沿って接続。[画面](design/MessageEvents-159.png)・[試験記録](quality/message-events-159.md)。
- #160 は強制終了と通常終了を取り込んで識別。[画面](design/Terminate-160.png)・[試験記録](quality/terminate-event-160.md)。
- #161 は位置省略時の名称が側面パネルで切れる問題を修正。[小画面](design/Implicit-161.png)・[試験記録](quality/implicit-labels-161.md)。
- #162 はタイマーの開始・待機を時計で表し、式を保持。[画面](design/Timers-162.png)・[試験記録](quality/timer-events-162.md)。
- #163 はストアの実体名と図の表示名を別に保持。[試験記録](quality/data-store-refs-163.md)。
- #164 はレーンのない内部枠で縦指定を保持。[試験記録](quality/pool-orientation-164.md)。
- [返信か期限を待つ例](../crates/flow_storage/fixtures/event-gateway.bpmn)は #165 で取込・編集・再開に対応。[試験記録](quality/event-gateway-165.md)。
- [受信と受領通知の例](../crates/flow_storage/fixtures/message-tasks.bpmn)は #166 で取込・編集・再開に対応。[試験記録](quality/message-tasks-166.md)。
- [通知方法の分岐と合流](../crates/flow_storage/fixtures/inclusive.bpmn)は #167 で取込・編集・再開に対応。[試験記録](quality/inclusive-gateway-167.md)。
- #168 で順序フローの isImmediate と条件式 ID を保持。式は実行しない。[試験記録](quality/flow-attributes-168.md)。
- #169 で MIWG A.1.0 の宣言を維持して別名保存できる。[試験記録](quality/miwg-reference-169.md)。
- #170 で MIWG A.2.0 の排他分岐・合流の × 非表示に対応。[試験記録](quality/exclusive-marker-170.md)。
- #171 で外部図のゲートウェイ名と図形が縮小時に重なる問題を補正。[試験記録](quality/gateway-labels-171.md)。
- 境界イベントを起点とする経路を読み取り専用で表示できる。[試験記録](quality/boundary-review-172.md)。
- 通常サブプロセスの明示的な既定属性を保持。補償は保護する。[試験記録](quality/subprocess-defaults-173.md)。
- #213〜215 はイベント起動の[比較](quality/event-trigger-213.md)、[描画](quality/event-outline-214.md)、[メッセージ開始の限定往復](quality/event-roundtrip-215.md)。[割込・非割込](quality/start-interruption-216.md)も保持する。[タイマー・条件・シグナル](quality/event-starts-217.md)の単一開始にも対応。新規配置は未対応。
- #172 の閲覧対応のうち単一定義の境界イベントは条件付きで編集・保存できる。[試験記録](quality/boundary-edit-174.md)。
- 境界イベントの名称を外側に配置し、画面と選択範囲を一致させる。[試験記録](quality/boundary-labels-175.md)。
- 協調図の共通平面にある複数プロセスの対応部分を閲覧できる。[試験記録](quality/collaboration-review-176.md)。
- レーンの左端に近い工程を避けて見出し幅を調整。[試験記録](quality/lane-headings-177.md)。
- 文書内の呼出先が解決できる呼出アクティビティを閲覧可能。[試験記録](quality/call-review-178.md)。
- 外部33図の確認では編集取込18件、閲覧15件。多段の内訳も閲覧に対応。[試験記録](quality/nested-review-179.md)。
- 展開中のサブプロセスとプロセス呼出の見出しは内訳までの高さに制限する。[試験記録](quality/subprocess-headings-180.md)。
- #181 は単一プロセスの共通タスク呼出を編集・再保存可能。[試験記録](quality/global-calls-181.md)。
- #182 は3種類の反復記号と単純な指定の保存に対応。[試験記録](quality/loop-markers-182.md)。
- #183 はサブプロセス内のテキスト注釈と点線を復元。[試験記録](quality/inner-annotations-183.md)。
- #184 は展開呼出を含む共同作業図でレーンの所有プロセスを照合。[試験記録](quality/lane-scope-184.md)。
- #185 は複数プールにまたがる単層の縦レーンを閲覧可能。[試験記録](quality/vertical-lanes-185.md)。
- #186 は縦レーンの親子と同じ階層の別列を復元。[試験記録](quality/vertical-children-186.md)。
- #187 は横の親子と独立行の混在を閲覧可能。[試験記録](quality/sibling-lanes-187.md)。
- 取付先より先に宣言された境界イベントも前面で表示・印刷・選択できる。[試験記録](quality/boundary-order-188.md)。
- 境界イベントから同一文書の escalation を参照し、名前・コード・定義の前後関係を維持。[試験記録](quality/escalation-refs-189.md)。
- 中間送出と終了で escalationEventDefinition と文書内参照を維持。境界での受信と矢じりの塗りを区別。[試験記録](quality/escalation-throw-190.md)。
- シグナルの開始・中間受信／送出・境界・終了と文書内の signalRef を編集後も保持。[試験記録](quality/signal-events-191.md)。
- タスクに付く境界イベントと名前の重なりを避け、縮小時は既存の省略表示を適用。[試験記録](quality/boundary-insets-192.md)。
- エラー終了と割り込み境界エラーを識別。errorRef・errorCode と省略を保持。[試験記録](quality/error-events-193.md)。
- 条件開始・中間条件受信・境界条件を取り込み、式の本文・ID・型・言語と空要素を保持。[試験記録](quality/conditional-events-194.md)。
- 子要素を持たない名前付き中間リンクを同じ親の中で照合し、表示名と別に保持。[試験記録](quality/link-events-195.md)。
- タスクとデータオブジェクト参照・データストア参照の単純なデータ関連を閲覧。変換・複数ソースは対象外。[試験記録](quality/data-links-196.md)。
- 展開中のタスクから同一プロセス直下の注釈への無向関連を閲覧できる。[試験記録](quality/outer-notes-197.md)。
- 旧図の保存形式を維持する。並列や新しいタスクを含む図を旧版で編集できる保証はない。サンプルの XML Schema 検証は構造の確認に限る。

## 次の実装候補

1. 外部ツールのラベルや付加情報を取り込める範囲を広げる。
2. 内部プールの直接編集、複数プロセスへの対応を広げる。
3. サブプロセスの多段化、呼出先、注釈とデータの受け渡し、表の残るイベントを扱う。
4. さらに中間・境界イベント、起動用イベントベース・複合ゲートウェイ、他のタスク種別、反復・複数インスタンス・補償・トランザクション、会話と相関を検討する。

いずれも候補。記法ごとに編集、履歴、XML と DI の往復、未対応情報の保護、比較、印刷、支援技術を確認する。コレオグラフィーの作図とプロセスの実行は [OMG §2 の別の適合区分](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=31) として扱う。
