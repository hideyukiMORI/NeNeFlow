# タスク内プロパティの作成・編集と入出力の関連

2026-12-23 JST　[#406](https://github.com/hideyukiMORI/NeNeFlow/issues/406) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0188](../adr/0188-task-properties.md) · [一覧](../design/TaskProperties-406.png) · [詳細](../design/PropertyFields-406.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・113〜118・129〜136、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #405](https://github.com/hideyukiMORI/NeNeFlow/pull/405) の 4da04aa。手元676件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51287925975) が成功し main 同期済み。

## 調査と実装

- [OMG BPMN 2.0.2 §10.4.1](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=238) と既存の取込・書出しを照合。タスク所有の property は図形なしで保持できる。flow_domain・flow_edit の Edit::AddProperty で宣言を末尾へ追加し Property_n を採番。Edit::ChangeParameter を共有して改名、状態名の変更・解除と未接続の削除を行う。最後の宣言を消したときは空の一覧も除く。入出力集合と isCollection は作らない。
- 接続と付け替えの検査で所有するタスクを照合。同じプロパティへの入力と出力を区別する。flow_view の F7 一覧で P か「プロパティ」を選ぶ。左右で接続の方向だけを切り替え、選択中のプロパティを維持。入出力の選択位置を別に保存する。関連数と解除の対象を方向別に表示。付け替え候補に種類と ID を添える。12言語の表示と操作名を更新。
- flow_review はプロパティの片側だけの宣言を見落としていた。同一タスク・同じ所属の照合で旧・新の宣言の有無も報告する。片方でも読取専用の解析では欠落の確定を避ける。入出力仕様、配置、線の接続先を別に数える。依存・保存形式の変更なし。

## 試行と検証

1. Claude の design プラグインで架空例を相談。Canvas の視覚共有が使えず文章で受領。方向をタブと関連画面の見出しに残し、行を切り替えても種類と入出力の件数を確認できるようにした。
2. 比較の旧・新を任意にした際に参照の型不一致を修正。一覧位置の決定は可変借用の前に移動。Clippy の行数と複雑さの超過に対し、プロパティ比較、比較画面の由来確認、テストの関連操作を分離。最初の origin フィルターは別の座標テスト3件に一致したため、confirmation で由来確認を明示的に検証した。
3. 低優先度・各1並列。cargo test --locked の flow_edit property は2件、flow_storage property は5件、flow_view の parameter_panel と confirmation は27件、追加の mixed_reconnect は1件成功。方向、同名の入出力項目からプロパティへの付け替え、別タスク拒否、状態 ID、匿名状態、接続中の削除拒否、読取専用、4行目からの選択復元、取消後の採番を確認。対象5クレートの cargo fmt と cargo clippy --all-targets --locked -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。
4. D:/NeNeFlow/outputs/406-task-properties の一時ドライバで Editor・Controls・EditSession と Direct2D を使用。通常・ユーザー・手動タスクの4図を白紙から作成し、うち2図は入出力仕様なし。追加、改名、状態名、追加2回、未接続削除、出力、入力、出力の付け替えの9手を取り消し、再実行で同じ図に戻した。前後比較で宣言2、仕様変更0、追加線の保留2。付け替えだけなら受渡先1、配置0。保存・再開後にも追加可能。印刷 HTML に点線矢印2本を確認し、内部の状態名が図に現れないことを確認。
5. 日本語1180×720と700×590、英語960×640の150%、ドイツ語680×420の最小未満で描画。狭い画面の補助文は省略表示あり。bpmn-moddle で宣言・状態・端点・DI を照合し再保存。4図とも警告0、Import で差分0。再編集で状態名を解除し入力を別のプロパティへ付け替え、別名保存、再開、原本バイト一致を確認。前後・外部往復・再編集の16ファイルが BPMN20.xsd に適合。台帳の初版登録、下書き、確定、旧版の復元、バックアップ復元と再開、ファイルのバイト一致を確認。

実キー入力・実機印刷・全言語の目視は未確認。プロセスやイベント所有のプロパティ、型、変換、複数ソースなどは残る。必須検査、Ready 後の CI と統合結果は #406 の PR と親の履歴で追跡する。
