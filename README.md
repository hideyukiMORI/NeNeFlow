# NeNe Flow

**業務フローを白紙から描き、編集し、現場で使う最新版と手順書を管理する。**

Windows 11 x64 向けのローカルアプリ。コード名 Flow、製品名は仮称。BPMN 2.0 XML を使う。比較は改訂内容を確認するための補助ツール。

## 開発状況

**M2 の印刷・PDF 配布まで実装済み。** 起動すると白紙の作図画面が開く。左で工程を選んで配置し、接続と条件を編集して保存できる。比較は右上の「比較ツール」から開く。次は M3 の業務一覧と現行版・下書きの管理。

[購買申請のサンプル](docs/design/購買申請.bpmn)を「開く」で読み、手元の新しい名前で「別名保存」すると編集を試せる。[保存した業務図の画面](docs/design/Editor-72.png)も参照。

[製品構想](docs/VISION.md) · [ロードマップ](docs/ROADMAP.md) · [実装 TODO](docs/todo/current.md) · [仕様](SPECIFICATION.md) · [編集画面案](docs/design/README.md) · [実装方法](docs/IMPLEMENTATION.md) · [規約の入口](AGENTS.md)

## 作図を試す

`cargo run --release --locked -p flow_app` で起動する。[購買申請の実画面と入力例](docs/design/Review-70.md)も参照。

1. 左の開始イベント、タスク、排他分岐、終了イベントを選び、中央をクリックして配置する。タスクの名前を入力し Enter で確定する。
2. 「接続」を選んで始点、終点の順にクリックする。線を選ぶと右側で条件式を編集できる。排他分岐の条件がない経路には既定を指定できる。
3. 選択・移動で図形をドラッグする。背景ドラッグで画面を移動し、ホイールで拡大縮小する。右上の「比較ツール」から「作図に戻る」で選択と倍率を保ったまま戻れる。

4. 「レーンを追加」で担当名を入力し、工程の中心を帯にドラッグする。帯の左端の名前を選ぶと、工程ごと上下に移動できる。「中央に揃える」は帯の中の工程を同じ高さに揃える。レーンを削除しても工程と線は残る。
5. 接続線をドラッグして折れ点を追加する。四角をドラッグして移動し、右の「折れ点を解除」で中間点をまとめて消せる。

[担当別の申請図](docs/design/担当別申請.bpmn)と[再読込後の画面](docs/design/Lanes-74.png)。同じ大きさの横向きレーンを一段の階層で扱う。比較ツールの対象に担当の変更は含まれない。

1〜4 で配置、C で接続、V で選択。矢印で位置調整、Page Up / Down で要素の選択、Enter で決定。F2 で改名、Esc で中止。Ctrl+Z / Y で取消・やり直し。文字入力中は文字だけが対象。

## 印刷・PDF 保存

1. 編集できる図で「印刷・PDF」または Ctrl+P を選ぶ。業務図のコピーを保存してよい場所に、新しい名前で HTML を作る。現在の未保存の変更も含む。BPMN や編集履歴は変わらない。
2. 開いた[印刷プレビュー](docs/design/Print-75.png)で A4 / A3、縦横、倍率、改ページを選ぶ。「用紙に合わせる」で図を収める。改ページは自動・レーンごと・指定レーンの前から選べる。長い名称は番号を付け、図の下か末尾に全文を載せる。
3. 「印刷・PDF 保存」でプリンターまたは「PDF に保存」を選ぶ。ブラウザー側は用紙と向きを合わせ、倍率100%、ヘッダーとフッターなし。ページ数を確認して出力する。[A4 横の PDF 例](docs/design/Print-75.pdf)。

HTML は作成時点の図を含む独立ファイル。ブラウザーで印刷を取り消しても残る。不要になったら削除する。自動で開かない場合は Chrome など JavaScript が使えるブラウザーで開く。業務図を更新したら新しく作り直す。読取専用と白紙は出力対象外。

## 保存して続ける

- Ctrl+S で保存、Ctrl+Shift+S で別名保存、Ctrl+O で開く。初回と別名保存は新しい名前の `.bpmn` を指定する。ハードリンクを作成できるローカルの保存先を使う。
- 外部でファイルが変更された場合、保存を止めて編集中の内容を残す。別の名前で保存し、必要なら比較ツールで確認する。
- 新規・開く・終了の際、変更が残っていれば[確認画面](docs/design/Confirm-72.png)が開く。保存を中止した場合や保存中にさらに編集した場合は切り替えない。再起動後は「開く」で同じ図を選ぶ。取消履歴は再開時にリセットする。

### 外部 BPMN を開く

「開く」でファイルを選ぶと、タブに状態、画面下部に理由や保存方法が表示される。

| 表示・試料 | できること |
| --- | --- |
| [外部図](crates/flow_storage/fixtures/approval-old.bpmn) | 工程名や条件、配置を編集できる。Ctrl+S でも未使用の名前を選び、Flow 形式で保存する。次回からそのコピーを上書きできる。[実画面](docs/design/Import-73.png) |
| [読取専用](crates/flow_storage/fixtures/external-custom.bpmn) | 独自属性などを保持できないため、対応する部分のみ表示する。選択や拡大は可能。編集と保存は無効。[実画面](docs/design/ReadOnly-73.png) |
| [診断](crates/flow_storage/fixtures/duplicate-task.bpmn) | 重複 ID、複数プロセス、必要な座標の不足などがある。今の図と履歴を残す。 |

取り込みは単一プロセス、対応する工程と順序フロー、図形・経路の座標が揃い、要素の並びが Flow の出力と一致する範囲。別名保存ではモデル ID、名称、条件、座標を維持し、targetNamespace と図形用の補助 ID は Flow 形式に変換する。[取り込み条件](docs/adr/0031-external-bpmn.md)と[原本の競合検出](docs/adr/0029-save-reopen.md)を参照。

## 画面設定と比較ツール

### テーマを選ぶ

右上の「テーマ」に NeNe Nib・Folio・Ledger と共通の125種類と Flow 独自の Navy が並ぶ。既定は Navy の標準色 Azure。アクセントの「標準」はテーマに連動する。Azure、Iris、Rose、Cyan、Lime を指定すると、テーマを変えてもその指定が続く。

英数字で名前を検索できる。例えば「Tokyo N」で4件に絞り、Enter で先頭を試す。矢印でプレビュー、ホイールや PgUp / PgDn でページ移動、× で検索を解除する。「適用」で Windows の利用者ごとに保存し、次回起動時に復元する。Esc または「キャンセル」で元の配色に戻る。「既定に戻す」も適用するまでは取り消せる。

[テーマ選択の実画面](docs/design/Themes-89.png) ・ [編集画面案で配色を試す](docs/design/Editor.dc.html)（ローカルで開く表示用見本） ・ [配色の出典](docs/design/ThemeSources.md)

### 比較できる内容

同一由来の単一プロセスを対象に、名称、条件、接続、分岐順、配置の変更と対応保留を区別する。図形があれば旧版と新版を同じ縮尺で表示する。経路の配置見出しに座標差を示し、明細には全座標を残す。

### 起動と操作

下記の開発環境で `cargo run --release --locked -p flow_app` を実行し、右上の「比較ツール」を開く。2件をまとめてドロップすると受取順に旧版・新版へ仮指定する。1件ずつ左右の欄にも置ける。選択ダイアログを使う場合は「旧版を選択」「新版を選択」で crates/flow_storage/fixtures 内の purchase-old.bpmn と purchase-new.bpmn を順に指定する。同じ由来と確認して「比較する」を押すと条件と配置が各1件表示される。「配置を隠す」を選ぶと条件1件が残る。元に戻してもファイルは読み直さない。ファイルの再選択や「新旧を入替」で確認を解除し、前の変更表を消す。「中止」または Esc で実行中の比較を取り消す。Tab / Shift+Tab で移動し、Enter または Space で実行。変更表は右のつまみ、ホイール、上下左右キー、Page Up / Page Down、Home で移動する。Windows UI Automation から操作名、フォーカス、確認状態、変更表を取得できる。

### 図と条件を一緒に見る

[旧版](crates/flow_storage/fixtures/approval-old.bpmn) と [新版](crates/flow_storage/fixtures/approval-new.bpmn) を指定する。申請から部長承認へ向かう経路の折れ点と条件式が変わる。図の「1–2」は変更表の1番と2番を示す。「次へ」または F8 で次の変更、「前へ」または Shift+F8 で前の変更を表示する。先頭と末尾では移動できない方向を無効にする。配置を隠すと番号は「1」になる。座標のない要素は描かない。片側4000点を超える場合や描画範囲外のときは両図を省略し、変更表を残す。

### 購買の比較例

[旧版](crates/flow_storage/fixtures/purchase-old.bpmn) と [新版](crates/flow_storage/fixtures/purchase-new.bpmn) を比較した [日本語の変更表](crates/flow_storage/fixtures/purchase-report.txt)。
条件の金額と折れ点が同時に変わり、条件1件・配置1件として残る。式の実行は行わない。

## 開発を始める

Windows x64、Visual Studio Build Tools の C++ リンカーと Windows SDK、PowerShell 7、Python 3.11 以上、Git、Rust MSVC（eng/rust-version、rustfmt・Clippy 付き）が必要。ルートで実行する。

~~~powershell
pwsh -NoProfile -File ./eng/bootstrap.ps1
cargo fetch --locked
pwsh -NoProfile -File ./eng/check.ps1
~~~

初回だけローカルの Git フックを設定する。初回と Cargo.lock 更新時に依存を取得した後、検査はオフラインで実行可能。中核は外部 crate を使わない。
AYANE の「一つの意味に一つの正典経路」を採用。検査済みの範囲は [品質ゲート](docs/QUALITY_GATES.md) と [発火記録](docs/quality/gate-proofs.md) を参照。
