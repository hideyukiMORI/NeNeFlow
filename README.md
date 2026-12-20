# NeNe Flow

**業務フローを白紙から描き、編集し、現場で使う最新版と手順書を管理する。**

Windows 11 x64 向けのローカルアプリ。コード名 Flow、製品名は仮称。BPMN 2.0 XML を使う。比較は改訂内容を確認するための補助ツール。

## 開発状況

起動すると白紙の作図画面が開く。作図・接続・条件編集・取消と、補助ツールでの新旧比較を試せる。**作図のファイル保存は未対応。破棄して終了すると図は残らない。** 次の目標は **M1　白紙から作成して保存・再開**。ファイルを用意せずに購買申請を作り、翌日そのまま編集を続けられるところまでを一つの節目にする。

作成した図の [XML 形式](docs/adr/0028-bpmn-roundtrip.md)と[初版のサンプル](crates/flow_storage/fixtures/draft-v1.bpmn)を公開している。初版の読込処理は Flow の出力とバイト単位で一致する文書に限定している。

[製品構想](docs/VISION.md) · [ロードマップ](docs/ROADMAP.md) · [実装 TODO](docs/todo/current.md) · [仕様](SPECIFICATION.md) · [編集画面案](docs/design/README.md) · [実装方法](docs/IMPLEMENTATION.md) · [規約の入口](AGENTS.md)

## 作図を試す

`cargo run --release --locked -p flow_app` で起動する。[購買申請の実画面と入力例](docs/design/Review-70.md)も参照。

1. 左の開始イベント、タスク、排他分岐、終了イベントを選び、中央をクリックして配置する。タスクの名前を入力し Enter で確定する。
2. 「接続」を選んで始点、終点の順にクリックする。線を選ぶと右側で条件式を編集できる。排他分岐の条件がない経路には既定を指定できる。
3. 選択・移動で図形をドラッグする。背景ドラッグで画面を移動し、ホイールで拡大縮小する。右上の「比較ツール」から「作図に戻る」で選択と倍率を保ったまま戻れる。

1〜4 で配置、C で接続、V で選択。矢印で位置調整、Page Up / Down で要素の選択、Enter で決定。F2 で改名、Esc で中止。Ctrl+Z / Y で取消・やり直し。文字入力中は文字だけが対象。

## 画面設定と比較ツール

### テーマを選ぶ

右上の「テーマ」でベース25種類とアクセント5種類を組み合わせる。既定は Navy / Azure。選択中は即時プレビューし、「適用」で起動中の画面に反映する。矢印または Tab で移動し Enter で選択、Esc で取り消す。「既定に戻す」も適用前なら取り消せる。再起動時は既定に戻る。

[編集画面案で125通りを試す](docs/design/Editor.dc.html)には、この HTML をローカルで開く。右上の2つの選択欄で見た目を試せる。作図操作は見本。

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
