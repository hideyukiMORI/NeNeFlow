# F6 からストア宣言の属性を編集する

2026-12-23 JST　[#390](https://github.com/hideyukiMORI/NeNeFlow/issues/390) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0180](../adr/0180-store-fields.md) · [管理画面](../design/StoreFields-390.png) · [無制限の指定](../design/StoreLimit-390.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・049・119・120・125〜128、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #389](https://github.com/hideyukiMORI/NeNeFlow/pull/389) の 0619eb6。手元631件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51255027742) 成功。#388 終了、main 同期、試験実行物の整理を確認。

## 変更と判断

- flow_view の StorePicker が宣言ごとに ID・名称・参照数・属性を一覧用に取得。F6 の選択行に合わせ、上部に容量、無制限の明示・省略、宣言の状態名を表示する。別名の割当や参照の状態名は従来の F4 と F3 のまま。
- 属性をクリック、または Tab と Enter で開く。整数以外は入力を残して案内。空欄で容量と状態名を解除する。無制限は上下キーまたはクリックで選び、確定までは未反映。指定済みの容量は無制限でも保持中と表示。決定時だけ既存の Edit::SetStoreAttribute を送り、取消と決定後は ID によって選択ページ・行を復元し編集欄にフォーカスを戻す。閲覧専用では入口と確定を保護。12言語の文言と支援技術向けのボタン、ラジオボタンを追加。公開 API、依存、保存形式、XSD の変更なし。
- Claude の design プラグインを明示し /design の Canvas による視覚共有を説明。design:design-critique が適用され、Canvas の道具は使えず文章による助言。3区画、現在値、保持中の注記、縦並びの3択、選択復帰を採用。既存の行と下部の操作を維持するため属性は上側に置き、見出しに宣言 ID を表示。

## 試行・検証

他のセッションへの負荷を抑えるため BelowNormal、ビルドと試験の並列度各1。追加作業コピーなし。検証材料は D:/NeNeFlow/outputs/390-store-fields/。

- 初回は文字描画に必要な可変参照が不足し2関数を修正。続いて Clippy がアクセシブル名の関数長、操作一覧と試験用編集処理の複雑さを指摘。ラベルとモーダルの操作を分離、属性用の試験入力を一覧の試験にまとめた。
- `cargo test --locked -p flow_view --lib -- store_picker store_management_ store_assignment_ store_reference_ modal:: language:: accessible:: data_properties_ tool:: canvas_text:: editor::keyboard action::` は41件成功。未使用宣言へのページ移動と復帰、容量42を保つ3通りの指定、不正な小数の再入力と取消、宣言と参照の区別、解除、改名、削除拒否、割当を確認。さらに閲覧専用への変更後の確定拒否、12言語の容量欄の ID・項目名・値、無制限の3候補の役割と選択状態の3件成功。cargo fmt -p flow_view、cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（陰性32件含む）成功。
- Editor と EditSession で白紙から2つの参照と同名の2宣言を作成。片側を共有し、座標による押下・解放で各欄を開き、+0042、無制限のはい、宣言の状態「保管中」を確定。比較は共通定義1件、配置・参照データ変更0件。3回ずつ取消・再実行、保存再開後に無制限をいいえへ変更して取消、原本バイト一致と印刷 HTML の「受領台帳 [受付済]」「確認用」を確認。
- Direct2D オフスクリーンで日本語1180×720の一覧・700×590の選択画面、英語960×640の150%表示、実ウィンドウ下限未満のドイツ語680×420を確認。最小条件では管理画面の上端を8に保った。下限未満で左パレットが密になる既知の制約は残る。
- bpmn-moddle 再保存は3例とも警告なし。有限と解除は差分0。明示 true は [#388 の記録](store-attributes-388.md) と同様に省略され、共通定義の差分1。無損失に数えない。再取込後に再編集と取消を確認。生成8、変更・解除2、外部再保存3の計13ファイルで BPMN20.xsd 合格。タスクを含む図で有限版の台帳登録、無制限版の下書き保存・版確定、旧版の下書き復元、別台帳へのバックアップ復旧を検証。各版・全項目とファイル内容が一致。

## CI で判明した DPI 初期化への依存

初回 e336f34 は手元の必須検査638件成功後、[CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51258115045) の12言語のアクセシビリティ試験1件が失敗した。winsafe の DPI 取得がプロセスに対する SetProcessDPIAware を呼び、アクセス拒否が発生した。PR を Draft に戻し、実画面の倍率をツリー生成時に一度だけ取得し、全ノードと比較結果の矩形に同じ倍率を渡すように変更。試験では同じツリー生成処理に100%・150%の倍率を渡す。役割と文言に加え、150%時に容量ボタンが216×84になることを検証した。

`cargo test --locked -p flow_view --lib -- store_management_accessible accessible::` の対象3件、Clippy と規約検査に合格。CI 設定、試験の並列度設定、ゲートに変更はない。

## 引き継ぎ

実機でのキー・支援技術による読上げ・物理印刷は未確認。型参照、関連の作図、入出力などを含む PM 全体は未達。申請・公開なし。必須検査と CI、統合結果は PR と親 Issue に追記。
