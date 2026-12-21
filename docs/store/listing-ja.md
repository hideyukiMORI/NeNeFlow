# NeNe Flow　日本語掲載原稿案

対象は Windows 11 x64。予約名と一致するか確認する。初回の掲載言語は日本語を候補とし、プレビュー言語の全面対応は掲載しない。

## 短い説明

業務の流れを図に描き、改訂の履歴と、工程ごとの担当や手順書をまとめて管理できます。

## 説明

購買申請なら、申請、金額の確認、承認、差し戻しを図に描きます。誰がどこを担当するのかはレーンで分け、判断の条件は分岐に書き込みます。

図を運用し始めたら、業務台帳に現行版を残したまま下書きを編集できます。担当者が変わったときは、工程に結び付けた資料や次の見直し予定を確認できます。改訂前後の図を並べて、名称や条件、経路、配置の違いも確認できます。

- 白紙からの作図、取消・やり直し、グリッドと位置合わせ
- BPMN 2.0 XML の対応範囲で保存と再編集
- 業務ごとの現行版、下書き、履歴、旧版からの復元
- 工程の担当、手順書へのリンク、見直しの記録
- ブラウザーの印刷機能を使った印刷と PDF 保存

新しい図の保存には、ハードリンクを作成できるローカルフォルダーを使います。外部の BPMN は内容に応じて別名保存、読取専用、または診断となります。すべての BPMN 要素の編集には対応していません。ワークフローの実行や条件式の評価は行いません。台帳のバックアップには手順書の参照先が入ります。手順書本体は別に保管してください。

## 掲載画像の候補

1. [担当レーンと承認工程](images/lanes-ja.png)　申請者と承認者の仕事をレーンで分け、部長承認の担当を確認できます。
2. [金額による分岐](images/decision-ja.png)　50万円以上の申請が部長承認に進むように、経路の条件を図に記録できます。

日本語、1600×1000 px、125%。#114 と #120 の組合せで既存のサンプルを実際の描画処理に渡した確認用画像です。最終版のインストール後に同じ図を開き、担当別申請の「部長承認」と購買申請の条件付き経路をそれぞれ選択して再撮影します。

## 登録時の確認

- カテゴリ候補は仕事効率化。キーワード候補は BPMN、業務フロー、業務手順、フローチャート、業務改善。
- 画面候補は購買申請の作図、分岐条件とレーン、改訂履歴、担当と手順書、印刷プレビュー。合成したデータを使い、現在の版で撮影する。
- 外部アカウントは不要。ブラウザーや手順書の閲覧アプリは別途必要。Windows の関連付けに従う。
- 発行者と問い合わせ先、地域、価格、公開範囲、年齢区分、プライバシーの公開 URL を確認する。
- [サポート原稿](support-ja.md)に発行者が管理する連絡先を添える。[プライバシー原稿](privacy-ja.md)と併せて公開先と内容の確認が必要。
- 年齢区分の回答準備では、利用者が自分で扱うローカル文書と、アプリ自体が提供するコンテンツを区別する。アプリ内の他ユーザーとの通信、広告、購入機能は今回の実装にない。実際の設問と最終版を照合し、発行者が回答する。

## 認定担当者向けメモ案

NeNe Flow is a Windows desktop editor for BPMN diagrams and local workflow records. It requires runFullTrust to run its existing Win32 executable, render with Direct2D and DirectWrite, let users open and save their own documents, and open a selected manual or the locally generated print preview in the associated application. It does not require administrator access or an app account.

1. Start the app. Choose タスク (Task), click the canvas, enter a name, and select 確定 (OK).
2. Select 保存 (Save) and choose a new .bpmn filename in a writable local folder supporting hard links. After saving, close the app, reopen it, and select 開く (Open) to verify the diagram.
3. Choose 印刷・PDF (Print/PDF) and save the preview to a new .html file. Use the browser's print command or cancel the print dialog.
4. To check changes without saving, rename the task, choose 新規作成 (New), and cancel. The existing diagram should remain open.
5. To try the local register, open a saved diagram, select 業務一覧 (Workflows), then 新規台帳 (New register). Choose a new .flowbook file and select この図を初版登録 (Register first revision). Enter a workflow name and confirm. The draft opens. Saving changes to the draft keeps the current revision intact.
