# ストア宣言の改名と未使用宣言の削除

2026-12-23 JST　[#386](https://github.com/hideyukiMORI/NeNeFlow/issues/386) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0178](../adr/0178-store-management.md) · [画面例](../design/StoreManagement-386.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・049・109・119・120・124〜126、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #385](https://github.com/hideyukiMORI/NeNeFlow/pull/385) の 8d29be4。手元616件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51248502567) 成功。#384 終了、main 同期、検証用実行物と生画像の整理を確認。

## 変更

- flow_domain と flow_edit に宣言名の変更・解除と未使用宣言の削除を追加。ストアごとの参照数を集計し、同名でも ID で識別。使用中の削除、異種・不明の ID、閲覧専用・改名限定等での操作を拒否する。宣言順と前後関係を維持し、カテゴリの索引を再構築。参照先、参照名、状態、配置を変えない。同値で履歴を追加しない。
- flow_app では新規文書にストア宣言だけ残った場合も未保存にする。flow_storage では外部文書に管理可能な宣言があり空の図面が存在する場合に構造照合と再解析を行い、一致時のみ別名保存で取り込む。スキーマ、書出し形式、依存関係に変更なし。
- flow_view のプロパティ右上と F6 で管理一覧を開く。選択した参照の割当先を優先、未選択なら先頭。F4 の候補と共通のページ操作を使い、管理時には未設定行を出さない。参照数が 0 の場合のみ削除を許し、確認画面に ID と名称を示す。初期フォーカスはキャンセル。改名入力と削除確認は別画面。12言語とアクセシビリティのラベルに反映。
- Claude の /design に Canvas での視覚共有と説明し design:design-critique で相談。Canvas は使えず、文章による助言のうち独立した入口、割当との区別、参照数、削除の無効化と確認を採用。宣言がなければ入口を隠す。

## 試行と検証

他セッションと並走するため BelowNormal、ビルドと試験の並列度は各1。作業用コピーなし。試験材料は D:/NeNeFlow/outputs/386-store-management/ に置いた。

- `cargo test --locked -p flow_edit -p flow_app --no-fail-fast -- store_management_ store_assignment_ data_tool_alone_ late_save_` で編集6件、アプリ3件成功。最後の図形を消した後の未保存、最後の宣言の削除と取消、同名・複数参照、履歴とカテゴリ名を確認。
- `cargo test --locked -p flow_view --lib -- store_picker store_management_ store_assignment_ store_reference_ modal:: language:: accessible:: data_properties_ tool:: canvas_text:: editor::keyboard action::` は初回35件成功。Clippy が表示判定と試験の複雑さを指摘。責務を分けて37件成功。確認試験の複雑さを再指摘され、表示確認を分けて同試験に再合格。
- 実際の Editor と EditSession で白紙にストア参照を2つ配置。同名宣言を2つ作り一方を共有、参照数2と0を確認。共有宣言を「受付 & 監査」に改名し他方を削除。比較は共通定義変更1、削除による要確認1、データと配置の変更0。2回ずつ取消・再実行し一致。保存・再開後の再編集と取消、原本バイト一致、印刷 HTML の「受領台帳 [受付済]」「確認用」を確認。
- Direct2D のオフスクリーン描画で日本語1180×720の管理、700×590の確認、英語960×640の150%表示を確認。実ウィンドウ下限を下回る680×420の合成条件では右の入口を確認。既存の左パレットがこの高さで密になるため、実用サイズの証跡には使わない。
- bpmn-moddle で同名、変更後、名称解除、参照がなく宣言だけの4例を警告なしで読み再保存。初回は宣言だけの再取込が MissingDiagram。空の平面の自己終了タグを疑ったが、原因は図形数だけで構造照合の前に拒否する判定。ADR に追記し修正。図面なし、別の対象、未知属性、注釈を含む入力は診断で保護。`cargo test --locked -p flow_storage --lib -- data_store_ external_inspection_ unsupported_external_details_ typed_tasks_protect_external_` は7件成功。再保存した4例とも Import、比較差分0、宣言とデータが一致、再編集と取消に成功。エラー分岐整理後にも空図面の試験と4例の読込に成功。生成と再保存を含む14ファイルを BPMN20.xsd で検証。
- タスクを含む図を台帳登録。宣言名の変更を下書き保存、版確定、旧版を下書きに復元。バックアップを別台帳へ復旧し、現行版・下書き・全項目・ファイル内容の一致を確認。
- 対象5パッケージの cargo fmt、cargo clippy --locked（--no-deps --tests -- -D warnings）、`python -B eng/conformance.py`（陰性32件を含む）成功。Draft 後の必須検査・CI・統合結果は PR と親 Issue に追記する。

## 引き継ぎ

実ウィンドウのキー操作、支援技術の実機読上げと物理印刷は未確認。ストアの容量・型・宣言自体の状態、データ関連の作図、入出力などが残る。PM の分野全体は未達。申請・配布なし。
