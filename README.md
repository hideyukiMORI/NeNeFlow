# NeNe Flow

**業務フローを改訂したとき、誰の判断がどこで変わるのかを、新旧の図から説明できるようにする。**

Windows 11 x64 向け。コード名 Flow（製品名は仮称）。初期段階。新旧ファイルの読取と単一経路の比較をライブラリで提供。XML の構文と単一プロセスの ID・順序フロー参照を検査し、条件本文と言語指定を取り出せる。同一由来を確認した単一プロセスの順序フローを ID で照合し、経路の名称、排他分岐の既定・順序と折れ点の変更を区別する。未対応要素と未評価の式を新旧別に集計する。一覧と種別ごとの件数は同じ結果から取得できる。同じ ID と種別のノードは名称変更と位置・大きさを比較する。Direct2D と DirectWrite で画面内の操作欄と変更表を描画する。BPMN DI に座標がある場合は新旧を同じ縮尺で並べる。保存は未実装。

[製品構想](docs/VISION.md) · [仕様と受入例](SPECIFICATION.md) · [技術選定](docs/adr/0002-native-rust.md) · [現在地](docs/todo/current.md) · [規約の入口](AGENTS.md)

## 試用画面

下記の開発環境で `cargo run --release --locked -p flow_app` を実行する。2件をまとめてドロップすると受取順に旧版・新版へ仮指定する。1件ずつ左右の欄にも置ける。選択ダイアログを使う場合は「旧版を選択」「新版を選択」で crates/flow_storage/fixtures 内の purchase-old.bpmn と purchase-new.bpmn を順に指定する。同じ由来と確認して「比較する」を押すと条件と配置が各1件表示される。「配置を隠す」を選ぶと条件1件が残る。元に戻してもファイルは読み直さない。ファイルの再選択や「新旧を入替」で確認を解除し、前の変更表を消す。「中止」または Esc で実行中の比較を取り消す。Tab / Shift+Tab で移動し、Enter または Space で実行。変更表は右のつまみ、ホイール、上下左右キー、Page Up / Page Down、Home で移動する。Windows UI Automation から操作名、フォーカス、確認状態、変更表を取得できる。

### 図と条件を一緒に見る

[旧版](crates/flow_storage/fixtures/approval-old.bpmn) と [新版](crates/flow_storage/fixtures/approval-new.bpmn) を指定する。申請から部長承認へ向かう経路の折れ点と条件式が変わる。図の「1–2」は変更表の1番と2番を示す。「次へ」または F8 で次の変更、「前へ」または Shift+F8 で前の変更を表示する。先頭と末尾では移動できない方向を無効にする。配置を隠すと番号は「1」になる。座標のない要素は描かない。片側4000点を超える場合や描画範囲外のときは両図を省略し、変更表を残す。

## 購買の比較例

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
