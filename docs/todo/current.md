# 現在地　2026-12-27

[最新の日報](daily-2026-12-23.md) · [引き継ぎ](handoff-2026-12-23.md) · [統合記録](integration-123-240.md) · [開発時の日報](daily-2026-12-21.md)

**#123〜#240 は全118件を main に統合済み。** 12月23日 05:25 に全 Issue の終了と開発版との内容一致を確認した。次版の公開・Store 提出は別管理。

Flow は業務フローを作成・編集し、現行版と担当資料を管理する Windows アプリ。**[M1〜M5](../ROADMAP.md) の実装と検証を完了。配布版の公開は別管理**。白紙からの作図、保存、再起動後の編集、外部図の別名保存と比較を利用できる。[実機で保存した購買申請](../design/購買申請.bpmn)で試せる。

[製品構想](../VISION.md) · [仕様](../../SPECIFICATION.md) · [ロードマップ](../ROADMAP.md) · [実装方法](../IMPLEMENTATION.md) · [画面設計](../design/README.md)

## 初回申請までの最優先目標

- [x] [#206](https://github.com/hideyukiMORI/NeNeFlow/issues/206) で初回申請の受入条件を決定し、main に統合した。
- [ ] [#361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) [Process Modeling 全範囲](../quality/process-modeling-206.md)の作図・編集・保存・再読込・比較・印刷を検証する。外部図の互換性から進める。読取専用・保持のみ・未検証の項目が残り、提出は保留中。

## 配布準備

- [ ] [#120 Microsoft Store 提出準備](../quality/store-readiness.md)　Windows 11 x64 の試験用 MSIX を生成し展開照合。正式な製品情報、クリーン環境の受入、掲載・認定の確認が残る。

## 実装と検証の記録

### Process Modeling の作図と相互運用

- [x] [#434 白紙から内部プールの通信図を作成・追加・保存](../quality/internal-pools-434.md)　ED-149。
- [x] [#432 横レーンで境界イベントを活動と一緒に編集・保存](../quality/boundary-lanes-432.md)　ED-148。
- [x] [#428 境界のメッセージ受信と割込変更](../quality/message-boundary-428.md)　ED-147。
- [ ] 複数の内部参加者を持つ協調図で各プール内に工程やレーンを作成する。ほかの残件は受入表を参照。
- [x] [#426 メッセージ開始・中間受信・中間送出・終了の作図](../quality/message-events-426.md)　ED-146。
- [x] [#424 データ型の宣言、7種類の割当先と呼出先の独立図での共有](../quality/item-assignments-424.md)　ED-145。
- [x] [#422 外部プールのある先頭図と呼出先の独立図](../quality/collaboration-pages-422.md)　ED-144。
- [x] [#415 中間メッセージ受信の作図とメッセージの宣言・共有](../quality/message-catch-415.md)　ED-143。
- [x] [#414 呼出工程と呼出先の作図・移動・文書全体の印刷](../quality/call-authoring-414.md)　ED-142。
- [x] [#418 同じ文書の別プロセスへの呼出を保存・再開・比較](../quality/process-diagrams-418.md)　ED-141。作図と移動は #414。
- [x] [#413 複数行注釈と無向関連の作図・編集](../quality/annotations-413.md)　ED-036・140、FR-010。
- [x] [#412 中間リンクの作図と順序フローへの復帰](../quality/link-pairs-412.md)　ED-081・139。
- [x] [#410 データの型定義と文書内参照の保存・再開・比較](../quality/item-definitions-410.md)　ED-138。
- [x] [#408 データオブジェクトの複数参照と共有定義の編集](../quality/shared-objects-408.md)　ED-123・137。
- [x] [#406 タスク内プロパティの作成・編集と入出力の関連](../quality/task-properties-406.md)　ED-136。
- [x] [#404 データ関連の選択・折れ点編集と受渡先の変更](../quality/data-link-routing-404.md)　ED-135。
- [x] [#402 入出力集合の編集、項目の所属・任意・実行中と対応先](../quality/io-sets-402.md)　ED-134。
- [x] [#400 入出力項目の属性編集と削除](../quality/parameter-fields-400.md)　ED-133。
- [x] [#398 入出力一覧からのデータ関連の接続・解除](../quality/data-link-panel-398.md)　ED-132。
- [x] [#396 タスクの入出力項目の確認・追加画面](../quality/task-io-panel-396.md)　ED-131。
- [x] [#394 タスクの入出力とデータ参照を結ぶ関連の作成・削除 API](../quality/data-associations-394.md)　ED-130。
- [x] [#392 関連のないタスクの項目の保持と入出力追加 API](../quality/task-parameters-392.md)　ED-129。
- [x] [#390 ストア宣言の容量・無制限指定・状態名の画面編集](../quality/store-fields-390.md)　ED-128。
- [x] [#388 ストア宣言の容量・無制限指定と状態の保持・編集 API・比較](../quality/store-attributes-388.md)　ED-127。
- [x] [#386 ストア宣言の改名・解除、参照数の表示と未使用宣言の削除](../quality/store-management-386.md)　ED-126。
- [x] [#384 ストア宣言を作成・割当・共有・解除](../quality/store-assignment-384.md)　ED-125。
- [x] [#382 データストア参照を配置・編集し共有宣言を保護](../quality/store-reference-382.md)　ED-124。
- [x] [#380 データ参照の状態名と定義の集合指定を編集](../quality/data-properties-380.md)　ED-123。
- [x] [#378 画面から単体のデータオブジェクトを作図・編集](../quality/data-tool-378.md)　ED-122。
- [x] [#376 データオブジェクトを編集APIから追加・改名・移動・削除](../quality/data-authoring-376.md)　ED-121。
- [x] [#374 データ参照の状態名を画面と印刷に表示](../quality/data-state-label-374.md)　ED-120。
- [x] [#372 データ定義と参照の状態を個別に保存・比較](../quality/data-state-372.md)　ED-119。
- [x] [#370 タスク内プロパティの状態を保存・比較](../quality/property-state-370.md)　ED-118。

- [x] [#368 タスクの入出力項目の状態を保存・比較](../quality/io-state-368.md)　ED-117。

- [x] [#366 入出力集合の部分集合と対応先を保存・比較](../quality/io-rules-366.md)　ED-116。

- [x] [#364 タスクの基本入出力仕様を比較](../quality/task-io-review-364.md)　ED-115。入出力設定の作図・編集は未対応。

- [x] [#362 タスクの入出力仕様と集合参照を別名保存](../quality/task-io-362.md)　ED-114。

- [x] [#240 単純なデータ入出力を持つ外部図の別名保存](../quality/data-link-import-240.md)　ED-113。

- [x] [#239 データ関連の両端と経路の比較](../quality/data-link-review-239.md)　ED-112。

- [x] [#238 データオブジェクトの集合指定を保持・表示](../quality/data-collection-238.md)　ED-111。

- [x] [#237 データの名称・参照先と配置を比較](../quality/data-review-237.md)　ED-110。

- [x] [#236 共通タスクとデータストアの定義を比較](../quality/definition-review-236.md)　ED-109。

- [x] [#235 スクリプトタスクの取込・比較](../quality/script-task-235.md)　ED-108。

- [x] [#234 タスクの種類別に実装方式を比較](../quality/task-implementation-234.md)　ED-107。

- [x] [#233 業務ルールタスクの取込と改名](../quality/business-rule-233.md)　ED-106。

- [x] [#232 メッセージなどの共通定義の比較](../quality/trigger-review-232.md)　ED-105。

- [x] [#231 内側の境界と空のレーン集合](../quality/nested-boundaries-231.md)　ED-104。

- [x] [#230 多段のサブプロセスと内部注釈](../quality/nested-roundtrip-230.md)　ED-103。

- [x] [#229 通信線のメッセージ参照](../quality/message-flow-ref-229.md)　ED-102。

- [x] [#228 取引先の返信と期限を待つ協調図](../quality/partner-waits-228.md)　ED-101。

- [x] [#227 プール側の通信の接続点](../quality/pool-ports-227.md)　ED-100。

- [x] [#226 送信・受信タスクの新規作図](../quality/message-authoring-226.md)　ED-099。

- [x] [#225 ゲートウェイ名と下端の線](../quality/gateway-labels-225.md)　ED-098。

- [x] [#224 協調図の分岐と合流](../quality/partner-gateways-224.md)　ED-097。

- [x] [#223 工程を含む協調図の改名](../quality/partner-tasks-223.md)　ED-096。

- [x] [#222 内部プールの向き](../quality/pool-orientation-222.md)　ED-095。

- [x] [#221 内部プールの見出しと種類](../quality/pool-labels-221.md)　ED-094。

- [x] [#220 複数の内部プール間の通信図を保存](../quality/pool-roundtrip-220.md)　ED-093。

- [x] [#219 協調図のプロセス宣言](../quality/process-declarations-219.md)　ED-092。

- [x] [#217 タイマー・条件・シグナルでのイベント起動](../quality/event-starts-217.md)　ED-091。

- [x] [#216 イベント起動時の割込](../quality/start-interruption-216.md)　ED-090、FR-018。

- [x] [#215 メッセージ開始のイベントサブプロセスの往復](../quality/event-roundtrip-215.md)　ED-089。

- [x] [#214 イベントサブプロセスの枠と開始記号](../quality/event-outline-214.md)　ED-088。

- [x] [#212 縮小した活動の条件選択](../quality/activity-labels-212.md)　ED-087。

- [x] [#210 活動の既定経路](../quality/activity-defaults-210.md)　ED-086、FR-015。

- [x] [#208 順序フローの始点記号](../quality/sequence-markers-208.md)　ED-085。

- [x] [#207 包含ゲートウェイの新規作図](../quality/inclusive-authoring-207.md)　ED-084。

### 外部図から台帳への引継ぎ

- [x] [#218 折畳み時の開始記号の変更番号](../quality/start-badges-218.md)　FR-019。

- [x] [#213 サブプロセスの起動指定の比較](../quality/event-trigger-213.md)　FR-017、ED-006。

- [x] [#211 プロセスの実行指定の比較](../quality/execution-review-211.md)　FR-016、ED-033。

- [x] [#209 縮小比較の変更番号](../quality/comparison-badges-209.md)　FR-014。

- [x] [#205 境界イベントの既定値による誤差分を解消](../quality/boundary-defaults-205.md)　FR-003〜007 / 013、ED-060 / 062。

- [x] [#204 外部図のプロセス名と内部参加者名を比較](../quality/process-names-204.md)　FR-001〜012、ED-006 / 062。

- [x] [#203 同じ協調図の改訂を所属確認付きで比較](../quality/collaboration-comparison-203.md)　FR-001〜011、ED-062 / 070 / 083。

- [x] [#202 図上の注釈と関連を比較](../quality/annotation-review-202.md)　FR-001〜008 / 010、ED-036 / 069 / 083。

- [x] [#201 外部図の説明文の改訂を比較](../quality/documentation-review-201.md)　FR-001〜009、ED-023、OP-001〜002。

- [x] [#200 子レーンの所属先も含めて比較](../quality/parent-review-200.md)　FR-003〜007。

- [x] [#199 工程の所属レーン変更を比較](../quality/lane-review-199.md)　FR-003〜007。

- [x] [#198 購買申請と公開図で改訂から復元までを検証](../quality/external-ledger-198.md)　ED-006、OP-001〜005。

### 次版の作図機能

- [x] [#197 プロセス直下の注釈と内部タスクの関連線を安全に表示する](../quality/outer-notes-197.md)　ED-083。

- [x] [#196 外部図のタスクとデータ参照を結ぶ入出力関連線を復元する](../quality/data-links-196.md)　ED-082。

- [x] [#195 同じ階層の名前付きリンクイベントを送出・受信別に往復する](../quality/link-events-195.md)　ED-081。

- [x] [#194 条件イベントの開始・中間受信・境界を条件式ごと往復する](../quality/conditional-events-194.md)　ED-080。

- [x] [#193 エラー終了と割り込み境界エラーの定義と参照を保持する](../quality/error-events-193.md)　ED-079。

- [x] [#192 境界イベントと取付先タスク名の重なりを縮小表示でも避ける](../quality/boundary-insets-192.md)　ED-078。

- [x] [#191 シグナルイベント5種と同一文書の signalRef を往復する](../quality/signal-events-191.md)　ED-077。

- [x] [#190 中間送出・終了のエスカレーションを外部図と往復する](../quality/escalation-throw-190.md)　ED-076。

- [x] [#189 境界イベントの escalationRef と同一文書の escalation を保持する](../quality/escalation-refs-189.md)　ED-075。

- [x] [#188 工程より先に宣言された境界イベントが隠れるのを防ぐ](../quality/boundary-order-188.md)　ED-074。

- [x] [#187 横の親子レーンと同階層の独立行を閲覧する](../quality/sibling-lanes-187.md)　ED-073。

- [x] [#186 縦レーンの親子と同じ階層の別列を表示する](../quality/vertical-children-186.md)　ED-072。

- [x] [#185 複数プロセスの縦レーンをプール別に閲覧する](../quality/vertical-lanes-185.md)　ED-071。

- [x] [#184 展開呼出を含む複数プロセス図でレーンの所属と表示を復元する](../quality/lane-scope-184.md)　ED-070。

- [x] [#183 サブプロセス内のテキスト注釈と関連線を所属先に合わせて表示する](../quality/inner-annotations-183.md)　ED-069。

- [x] [#182 外部図の標準反復・逐次と並列の複数インスタンスを区別して保持する](../quality/loop-markers-182.md)　ED-068。

- [x] [#181 同一文書のグローバルタスクを呼ぶ工程を編集・再保存する](../quality/global-calls-181.md)　ED-067。

- [x] [#180 展開したサブプロセスの見出しを内訳に重ねず表示する](../quality/subprocess-headings-180.md)　ED-066。

- [x] [#179 多段の埋め込みサブプロセスを閲覧](../quality/nested-review-179.md)　ED-065。

- [x] [#178 呼出アクティビティの閲覧](../quality/call-review-178.md)　ED-064。

- [x] [#177 左端の工程とレーン見出しの重なりを避ける](../quality/lane-headings-177.md)　ED-063。

- [x] [#176 単一平面の複数プロセスの閲覧](../quality/collaboration-review-176.md)　ED-062。

- [x] [#175 境界イベント名と折りたたみ記号の干渉を減らす](../quality/boundary-labels-175.md)　ED-061。

- [x] [#174 取り付け先と境界イベントの一体移動と保存](../quality/boundary-edit-174.md)　ED-060。

- [x] [#173 サブプロセスの既定属性を保持](../quality/subprocess-defaults-173.md)　ED-059。

- [x] [#172 境界イベントの参照と割込み表示](../quality/boundary-review-172.md)　ED-058。

- [x] [#171 縮小時のゲートウェイ名の重なりを補正](../quality/gateway-labels-171.md)　ED-057。

- [x] [#170 排他ゲートウェイの記号の非表示](../quality/exclusive-marker-170.md)　ED-056。

- [x] [#169 MIWG 基本図の BPSim 名前空間宣言](../quality/miwg-reference-169.md)　ED-055。

- [x] [#168 順序フローの即時指定と条件式ID](../quality/flow-attributes-168.md)　ED-054。

- [x] [#167 包含ゲートウェイの分岐と合流](../quality/inclusive-gateway-167.md)　ED-053。

- [x] [#166 送信・受信タスクと受信待ちの分岐](../quality/message-tasks-166.md)　ED-052。

- [x] [#165 返信または時間を待つイベントベース分岐](../quality/event-gateway-165.md)　ED-051。

- [x] [#164 レーンのない内部プールの縦向き指定を保持する](../quality/pool-orientation-164.md)　ED-050。

- [x] [#163 データストア宣言と図形の参照先を保持する](../quality/data-store-refs-163.md)　ED-049。

- [x] [#162 開始と中間受信のタイマー式を取り込む](../quality/timer-events-162.md)　ED-048。

- [x] [#161 位置指定のないイベント名を表示範囲に収める](../quality/implicit-labels-161.md)　ED-047。

- [x] [#160 強制終了を識別して取り込む](../quality/terminate-event-160.md)　ED-046。

- [x] [#159 メッセージ開始・終了と外部プールの接続](../quality/message-events-159.md)　ED-045。

- [x] [#158 メッセージの宣言と参照先を保持する](../quality/message-refs-158.md)　ED-044。

- [x] [#157 中間イベントの受信・送出を取り込む](../quality/intermediate-events-157.md)　ED-043。

- [x] [#156 外部図の複数行名を一行欄に表示](../quality/property-labels-156.md)　ED-042。

- [x] [#155 単一親と子レーンの保持](../quality/child-lanes-155.md)　ED-041。

- [x] [#154 グループと分類値、折りたたみ指定の省略](../quality/groups-154.md)　ED-040。

- [x] [#153 折りたたみサブプロセスの独立した内訳図](../quality/subprocess-plane-153.md)　ED-039。

- [x] [#152 内部プールと横レーンの向きの省略](../quality/optional-orientation-152.md)　ED-038。

- [x] [#151 データオブジェクトとストア参照の保持](../quality/data-references-151.md)　ED-037。

- [x] [#150 外部図のテキスト注釈と無向の関連](../quality/text-annotations-150.md)　ED-036。

- [x] [#149 未対応の関連線がある図の部分閲覧](../quality/association-review-149.md)　ED-035。

- [x] [#148 レーン宣言順と上下順の分離](../quality/lane-declaration-order-148.md)　ED-034。

- [x] [#147 真偽値属性の数値表記](../quality/boolean-attributes-147.md)　ED-033。

- [x] [#146 図面名・説明・解像度の保持](../quality/diagram-attributes-146.md)　ED-032。

- [x] [#145 手作業タスクの作図・取込](../quality/manual-task-145.md)　ED-031。

- [x] [#144 既存のタスクで省略された名称](../quality/unnamed-tasks-144.md)　ED-030。

- [x] [#143 幅と高さがゼロのラベル位置](../quality/point-labels-143.md)　ED-029。

- [x] [#142 レーン内の工程参照順の保持](../quality/lane-member-order-142.md)　ED-028。

- [x] [#141 図形を参照する接続線とレーン集合名](../quality/edge-references-141.md)　ED-027。

- [x] [#140 高さが異なる横レーンの入替](../quality/uneven-lanes-140.md)　ED-026。

- [x] [#139 Camunda Modeler の実行先属性](../quality/modeler-attributes-139.md)　ED-025。

- [x] [#138 矩形を省略したラベルと識別子](../quality/optional-label-138.md)　ED-024。

- [x] [#137 外部図のプレーンテキストの説明文](../quality/documentation-137.md)　ED-023。

- [x] [#136 同一文書の名前空間を指す参照](../quality/qualified-refs-136.md)　ED-022。

- [x] [#135 外部ゲートウェイの方向と明示既定値](../quality/gateway-direction-135.md)　ED-021。

- [x] [#134 工程と順序フローの混在した宣言順](../quality/model-order-134.md)　ED-020。

- [x] [#133 外部図の工程名とイベントの表示](../quality/external-text-133.md)　ED-019。

- [x] [#132 外部の単一参加者と無名レーン](../quality/starter-collaboration-132.md)　ED-018。

- [x] [#131 外部図のラベル書式とタスクのラベル位置](../quality/label-styles-131.md)　ED-017。

- [x] [#130 図形と経路が混在する平面の記載順を保持する](../quality/plane-order-130.md)　ED-016。

- [x] [#129 外部ラベルの位置・大きさを保持する](../quality/label-bounds-129.md)　ED-015。

- [x] [#128 外部BPMNの標準文書属性を保持する](../quality/document-attributes-128.md)　ED-014。

- [x] [#127 埋め込みサブプロセス](../quality/subprocess-127.md)　ED-013。

- [x] [#126 外部プールとメッセージフロー](../quality/message-flows-126.md)　ED-012。

- [x] [#125 外部図の入出力参照を保持する](../quality/flow-references-125.md)　ED-011。

- [x] [#123 並列分岐・合流](https://github.com/hideyukiMORI/NeNeFlow/issues/123)　ED-009。v1.0.0 からの変更を開発ブランチで検証。[BPMNの対応範囲と出荷例](../BPMN_COVERAGE.md)・[試験記録](../quality/parallel-123.md)。
- [x] [#124 ユーザータスク・サービスタスク](https://github.com/hideyukiMORI/NeNeFlow/issues/124)　ED-010。#123 を前提に[タスク3種を混在させた出荷図](../../crates/flow_storage/fixtures/task-shipping.bpmn)の作図・取込・原本保護を[開発ブランチで検証](../quality/task-types-124.md)。

### 表示言語

多言語化は M6。[表示言語の計画](../LOCALIZATION.md)でプレビューと正式対応を区別する。

- [x] [#112 作図画面の12言語プレビュー](../quality/gate-proofs.md#issue-112)　言語を選び、図を保ったまま操作名と案内を切り替える。
- [x] [#118 表示言語の保存と復元](../quality/gate-proofs.md#issue-118)　12言語の選択を利用者ごとに保存。作図面のタイトルと読み上げ用の名前も切り替える。
- [x] [#114 作図と入出力の案内](../quality/flow-2026-12-21.md)　6言語で読取専用・接続・吸着の案内、警告、入出力・印刷を検証。実機の全倍率と読み上げの確認は正式対応までに行う。
- [ ] [#115](https://github.com/hideyukiMORI/NeNeFlow/issues/115) で業務運用・設定・比較を翻訳し、6言語の受入を行う。
- [ ] M7 [#116](https://github.com/hideyukiMORI/NeNeFlow/issues/116) で追加6言語を同じ基準で確認する。

共通 UI の [#82 テーマ選択](https://github.com/hideyukiMORI/NeNeFlow/issues/82) を #70 で作図面・独自モーダル・タイトルバーへ展開。[#89](https://github.com/hideyukiMORI/NeNeFlow/issues/89) で共通125テーマと Navy、標準と5色のアクセント、名前検索、即時プレビューと再起動後の復元に更新した。既定の Navy の標準色は Azure。[実画面](../design/Themes-89.png)。

状態と受入結果の正本は [GitHub](https://github.com/hideyukiMORI/NeNeFlow/milestones)。先行欄は実装に必要な項目。完了時はこの要約と次の着手点を更新する。

### 実装済み　ED-001（#68）

[ADR 0025](../adr/0025-authoring-session.md) を受理。flow_edit の EditSession::blank と place_task で、入力ファイルや描画なしに白紙へ「申請する」を配置できる。同じ操作で同じ ID・矩形を得ること、重複 ID・不正座標を拒否し元の図を保つことを検証した。

### 実装済み　ED-002（#69）

[ADR 0026](../adr/0026-diagram-history.md) を受理。EditSession::apply で開始・終了、タスク、排他分岐の配置・移動・改名・削除と経路の接続・付替え、条件、既定経路、明示順、折れ点を編集できる。undo / redo は最大32操作。購買申請で接続を伴う削除と復元を確認し、[大きな図で保持量を計測](../quality/gate-proofs.md#issue-69)した。

### 実装済み　ED-003（#70）

[ADR 0027](../adr/0027-editor-canvas.md) に沿い、起動時は白紙の作図面を表示する。パレット、プロパティ、接続、パン、ズーム、取消、比較からの復帰を実装。[実画面とデザインレビュー](../design/Review-70.md)・[検証記録](../quality/gate-proofs.md#issue-70)。

### 実装済み　ED-004（#71）

[ADR 0028](../adr/0028-bpmn-roundtrip.md) で初版の保存形式を定義した。write_bpmn と read_bpmn は比較と同じ XML 境界を使う。白紙、未接続のタスク、購買申請の往復と、不正参照・未知の属性・未対応版の拒否を[検証](../quality/gate-proofs.md#issue-71)した。

### 実装済み　ED-005（#72）

[ADR 0029](../adr/0029-save-reopen.md) で保存と再開を接続。実機で購買申請を保存し、再起動後の変更、別名保存、書込失敗、外部更新時の原本保護を[検証](../quality/gate-proofs.md#issue-72)した。初版は Flow が再現できるバイト列だけを編集用に開く。

### 実装済み　ED-006（#73）

[ADR 0031](../adr/0031-external-bpmn.md) に沿って[外部図](../design/Import-73.png)の別名保存、[読取専用](../design/ReadOnly-73.png)の閲覧、開いた図を保つ診断を実装。[検証結果](../quality/gate-proofs.md#issue-73)。

### 実装済み　ED-007（#74）

[ADR 0032](../adr/0032-lanes.md) に沿い、レーンの追加・上下移動・改名・削除と工程の所属変更、中央揃え、折れ点の編集を履歴に統合。[担当別申請](../design/担当別申請.bpmn)の[再読込画面](../design/Lanes-74.png)・[検証結果](../quality/gate-proofs.md#issue-74)。

### 実装済み　ED-008（#75）

[ADR 0033](../adr/0033-print-preview.md) に沿い、作図面から[印刷プレビュー](../design/Print-75.png)を作成し、用紙・倍率とレーン境界の改ページを指定できる。[PDF 例](../design/Print-75.pdf)・[検証結果](../quality/gate-proofs.md#issue-75)。

### 実装済み　OP-001（#76）

[ADR 0034](../adr/0034-business-ledger.md) に沿い、[業務一覧](../design/Book-76.png)から業務番号で現行版と下書きを開き分ける。[サンプル台帳](../design/営業部.flowbook)・[改名と再起動の検証](../quality/gate-proofs.md#issue-76)。

### 実装済み　OP-002（#77）

[ADR 0035](../adr/0035-revision-history.md) に沿い、理由を付けて下書きを確定し、[版履歴](../design/History-77.png)から旧版を参照・復元できる。[サンプル台帳](../design/改訂履歴.flowbook)・[実機確認と競合テスト](../quality/gate-proofs.md#issue-77)。

### 実装済み　OP-003（#78）

[ADR 0036](../adr/0036-task-guides.md) に沿い、[現行版の工程](../design/Task-78.png)に担当・資料を登録する。参照切れと改訂後の要確認を一覧化し、確認後に引き継げる。[台帳例](../design/担当引継ぎ.flowbook)・[検証結果](../quality/gate-proofs.md#issue-78)。

### 実装済み　OP-004（#79）

[ADR 0037](../adr/0037-maintenance.md) に沿い、[担当別の期限と要確認件数](../design/Plans-79.png)を表示。確認結果と次回予定を版ごとに残す。[台帳例](../design/見直し台帳.flowbook)・[検証結果](../quality/gate-proofs.md#issue-79)。

### 実装済み　OP-005（#80）

[ADR 0038](../adr/0038-ledger-backup.md) に沿い、保存済みの台帳全体を[バックアップ](../design/見直し台帳.flowbackup)して新しい場所に復元できる。外部の手順書は参照先のみを含む。[実画面](../design/Recovered-80.png)・[検証結果](../quality/gate-proofs.md#issue-80)。

### 全体の順序

| 節目 | 仕様 | Issue | 先行 |
| --- | --- | --- | --- |
| [M1](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | ED-001 | [#68 編集文書の境界を決め、白紙から最初のタスクを作る](https://github.com/hideyukiMORI/NeNeFlow/issues/68) | 計画 #67 |
| [M1](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | ED-002 | [#69 図の編集操作を取消・やり直し可能にする](https://github.com/hideyukiMORI/NeNeFlow/issues/69) | #68 |
| [M1](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | ED-003 | [#70 起動画面と単一キャンバスから作図できるようにする](https://github.com/hideyukiMORI/NeNeFlow/issues/70) | #69 |
| [M1](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | ED-004 | [#71 作成した BPMN と図形を保存用 XML に往復する](https://github.com/hideyukiMORI/NeNeFlow/issues/71) | #69 |
| [M1](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | ED-005 | [#72 保存・再起動・再編集までの作業をつなぐ](https://github.com/hideyukiMORI/NeNeFlow/issues/72) | #70、#71 |
| [M2](https://github.com/hideyukiMORI/NeNeFlow/milestone/2) | ED-006 | [#73 外部 BPMN の編集可否を開く時点で示す](https://github.com/hideyukiMORI/NeNeFlow/issues/73) | #72 |
| [M2](https://github.com/hideyukiMORI/NeNeFlow/milestone/2) | ED-007 | [#74 担当レーンと分岐を含む図を編集する](https://github.com/hideyukiMORI/NeNeFlow/issues/74) | #73 |
| [M2](https://github.com/hideyukiMORI/NeNeFlow/milestone/2) | ED-008 | [#75 業務図を印刷・PDF 用に配置して配布する](https://github.com/hideyukiMORI/NeNeFlow/issues/75) | #74 |
| [M3](https://github.com/hideyukiMORI/NeNeFlow/milestone/3) | OP-001 | [#76 業務一覧と現行版・下書きの管理を導入する](https://github.com/hideyukiMORI/NeNeFlow/issues/76) | #72 |
| [M3](https://github.com/hideyukiMORI/NeNeFlow/milestone/3) | OP-002 | [#77 改訂を確定し、旧版を履歴から復元できるようにする](https://github.com/hideyukiMORI/NeNeFlow/issues/77) | #76 |
| [M4](https://github.com/hideyukiMORI/NeNeFlow/milestone/4) | OP-003 | [#78 現行版の工程に担当と手順書を関連付ける](https://github.com/hideyukiMORI/NeNeFlow/issues/78) | #77 |
| [M5](https://github.com/hideyukiMORI/NeNeFlow/milestone/5) | OP-004 | [#79 業務の見直し対象と確認記録を管理する](https://github.com/hideyukiMORI/NeNeFlow/issues/79) | #78 |
| [M5](https://github.com/hideyukiMORI/NeNeFlow/milestone/5) | OP-005 | [#80 業務図・版・関連情報をまとめて復元する](https://github.com/hideyukiMORI/NeNeFlow/issues/80) | #79 |

### 作図の改善　ED-003（#99）

[経費精算](../design/経費精算.bpmn)を白紙から作成し、ドラッグで接続できない問題を修正した。接続ツールと選択枠の四角から[経路を確認して確定](../design/Connect-99.png)できる。[検証記録](../quality/gate-proofs.md#issue-99)。

### 工程名と分岐条件の表示　ED-003（#101）

[経費精算の改善前](../design/Expense-99.png)で見つかった末尾1文字の折り返しと、金額条件が矢印から離れる問題を改善した。[等倍](../design/Task-100-101.png)・[80%](../design/Task-80-101.png)・[検証記録](../quality/gate-proofs.md#issue-101)。

### 密集した分岐の条件表示　ED-003（#103）

[経費の承認区分](../design/経費の承認区分.bpmn)で長い条件が別の線に重なる問題を改善。ラベルをクリックすると該当する経路を選べる。[選択時](../design/BranchSelected-103.png)・[縮小時](../design/BranchCompact-103.png)・[検証記録](../quality/gate-proofs.md#issue-103)。

### ドラッグ中の位置合わせ　ED-003 / ED-007（#105）

[工程の位置合わせ](../design/Align-105.png)と[折れ点の吸着・条件の追従](../design/BendSnap-105.png)に対応。Shift で一時解除する。195工程・182経路で[再描画を計測](../quality/gate-proofs.md#issue-105)。

### グリッド吸着　ED-003 / ED-007（#107）

[画面下のボタン](../design/Grid-107.png)と G キーで切り替える。初期値はオフ。新規配置、工程と折れ点の移動、Shift 解除、保存と再読込を[検証](../quality/gate-proofs.md#issue-107)した。

### グリッド設定の復元　ED-003 / ED-007（#109）

画面下の[「間隔」](../design/Spacing-109.png)から基本間隔を12〜96単位で指定する。吸着のオン・オフと間隔をWindowsの利用者ごとに保存。[再起動と取消の検証](../quality/gate-proofs.md#issue-109)を実施した。

### 密集した図での吸着　ED-003 / ED-007（#111）

同じ位置に揃う場合は近い工程にガイドを出し、近接した候補の境界では微小な往復で切り替わらないようにした。[実機での検証](../quality/gate-proofs.md#issue-111)。

作図の次の評価候補は、初回表示や条件選択時の応答時間。

## 実装済みの補助機能（#66 統合時点）

- flow_storage の InputPair::open は新旧ファイルを読取専用で各32 MiBまで取得する。
- InputPair::parse_bpmn は名前空間、上限、単一プロセスの ID・順序フロー参照を検査し、条件本文と言語を抽出する。
- flow_review::review_flows は同一由来の確認と所属 ID の一致を要求し、順序フローごとの条件・言語・接続先に加え、同じ排他分岐の既定と文書順・明示順を比較する。片側だけの ID は保留する。ReviewReport に両側の未対応要素と式の未評価件数がある。
- flow_domain::ChangeSet は対応済みの1本の条件と図形の比較。BPMNEdge の折れ点と条件変更を実ファイルで同時検証済み。

### 比較の変更表

経路の配置変更は、見出しに記載順の点番号、変わった軸と新旧値、接続先 ID の一致・変更を示す。点数が違う場合は点数の変化、片側に図形がない場合はその旨を示す。明細には新旧の全座標を残す。

FR-004〜006。ReviewReport::changes と count で変更項目別の一覧と件数を取得可能。ReviewReport の表示で日本語の根拠・新旧値を確認できる。開始・終了イベント、タスク、排他分岐、順序フローの名称も比較する。ノードの矩形は名称と独立に比較する。
ReviewSession は要求の差し替え、取消通知、遅延結果の破棄に対応。読取・解析・照合で同じ要求の中止を確認する。flow_app::ReviewWorker は1組を実行し、待機入力を最新1組に制限する。Windows の独自描画画面（ADR 0020、0024。UI Automation で操作と変更表を公開）で選択・ドロップ・入替・確認・比較・中止・変更表の閲覧と配置の非表示が可能。成功値は ReportText（全件・絞込各16 MiBまで）。解析失敗は新旧・行・列と日本語の理由を示す。新旧の図を同じ縮尺で表示し、スクロールできる変更表の番号を添える（ADR 0021、0022）。前後ボタンと F8 / Shift+F8 で選択項目と図の強調が同期する。比較画面での図の直接選択と比較結果の保存は未実装。[独自描画の設計例](../design/README.md)は別途閲覧できる。
