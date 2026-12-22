# Microsoft Store 提出準備　[#120](https://github.com/hideyukiMORI/NeNeFlow/issues/120)

2026-12-21 JST　**未提出。試験用識別子での梱包、展開照合、展開した exe での作図・保存・再読込と台帳の検証まで。** [配布方針](../adr/0049-store-package.md)と [Microsoft の提出準備チェックリスト](https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist)を参照する。

## 判定表

| 項目 | 状況 | 残る確認 |
| --- | --- | --- |
| 初回申請の機能範囲 | **未達・申請保留** | [#206 Process Modeling 受入表](process-modeling-206.md) の PM-001・002 を満たした統合版を提出候補にする。既存の試験用 MSIX は梱包手順の検証用。 |
| 製品情報 | 正式値の確認待ち | Partner Center の予約名、Name、Publisher、PublisherDisplayName を正確に照合。登録・本人確認・契約は発行者が確認 |
| 版、対象機種 | flow_app の Cargo.toml を版の入力とし、初回候補 1.0.0 から 1.0.0.0 を生成。Windows 11 Desktop x64、最小ビルド22000 | [パッケージ要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-package-requirements)と既存提出版との前後関係を照合 |
| 権限 | [手動パッケージ化](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-manual-conversion)に従って runFullTrust のみ | デスクトップの Win32 アプリとして利用者指定ファイルと関連資料を扱う理由を申告 |
| Release ビルド | MSVC x64、CRT 静的リンク、EXE に版と既存ロゴを収載。開発機の絶対パスを除去 | 正式候補は検証済みの main から再生成 |
| パッケージ | [MakeAppx](https://learn.microsoft.com/windows/msix/package/create-app-package-with-makeappx-tool) で pack / unpack、一致確認 | 署名は Store 配布時に行われる。ローカル検証用は未署名。正式製品版と混同しない |
| 許諾 | LICENSE、Rust 標準ライブラリ、依存の同梱ライセンス、共通テーマ出典一覧を収載 | Vim 個別5件、gruvbox、Material と Monokai の条件、静的リンク部分の再配布条件を含め発行前に確認 |
| 掲載ページ | [掲載原稿](../store/listing-ja.md)、[サポート原稿](../store/support-ja.md)と[プライバシー文案](../store/privacy-ja.md) | 発行者、連絡先、公開 URL、価格、地域、年齢区分、配布日、掲載内容の承認が必要 |
| 画像 | 300角の PNG と[掲載候補2点](../store/listing-ja.md#掲載画像の候補)を用意 | [画像要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)に沿い、候補版の実画面で再撮影。デスクトップは1366×768以上の PNG。個人名や実データを含めない |
| 品質 | 展開した試験版に対して日本語の作図、保存、再起動後の読込、台帳登録、下書き、履歴、バックアップ復元まで成功 | 統合後、作図・保存・再開と台帳の受入、キーボード、読み上げ、DPI、既存データ保持。正式言語は[受入計画](../LOCALIZATION.md)に従う |
| 配布検証 | 未実施 | クリーンな Windows 11 x64 でインストール、起動、保存、再起動、更新、アンインストールとデータ保持。WACK のレポート、判定、再試験を記録 |
| 最終判定 | 未実施 | PR Ready 前に pwsh -NoProfile -File ./eng/check.ps1、必須 CI、統合の確認。最終候補と検証した SHA-256 を一致させる。申請や公開は別途判断 |

## 作成と照合

Windows SDK の x64 MakeAppx と RC、PowerShell、Python、Visual C++ x64 ビルドツール、固定の Rust（rust-docs 含む）と取得済みの Cargo 依存が必要。リポジトリ直下で実行する。

```powershell
python -B eng/store/test_build.py
python -B eng/store/build.py
```

試験用の出力は D:/NeNeFlow/outputs/store-readiness/local-test-*。ディレクトリごとに版を含む MSIX、展開ファイル、report.json、SHA256SUMS、掲載用 Logo300.png がある。ローカル試験では分離された target を再利用する。正式候補には別の空の target を使う。

提出候補を作るときは最新の origin/main と同期したクリーンな main 上で、Partner Center の4項目をキー Name、Publisher、PublisherDisplayName、DisplayName の UTF-8 JSON としてリポジトリ外に用意する。秘密鍵や認証情報は含めない。値は形式検証に加えてダッシュボードと人が照合する。以下はアップロードを行わない。

```powershell
python -B eng/store/build.py --identity D:/NeNeFlow/outputs/store-readiness/identity.json
```

## 最終候補を取り違えないための照合

ビルドを行った同一のコミットで、出力先のうち確認する1ディレクトリを指定する。提出候補では作成時と同じ製品情報が必要。ローカル試験版は `--identity` とそのパスを外す。

```powershell
python -B eng/store/build.py --verify $BuildDirectory --identity D:/NeNeFlow/outputs/store-readiness/identity.json
```

`$BuildDirectory` はビルド時に表示した出力先。対象の未署名 MSIX、report.json、SHA256SUMS をまとめて保持する。HEAD・版・試験用または提出用の区分・MSIX 全体と内部ファイルの SHA-256・宣言と製品情報を照合し、同一環境の既知の絶対パスが混入していないことを再検査する。署名の真正性や予約の有効性は判定しない。署名した試験用コピーには別の SHA-256 を記録する。アップロードしない。

### 導入した試験用コピーの識別

ビルド機で上の `--verify` が成功した直後に次を実行し、結果を MSIX の SHA-256 とともに検証記録へ控える。

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $BuildDirectory 'report.json')
```

専用試験機で下記の手順2のインストール後と更新後に実行する。元の report.json と同じコミットの eng/store/verify-installed.ps1 を使用し、`$ReportPath` に転送した記録のパス、`$ReportHash` にビルド機で控えた64桁、`$PackageName` に Partner Center の Name を指定する。試験用 ID の場合は `-Mode local-test -Name NeNeFlow.LocalTest` とする。

```powershell
$installed = & ./eng/store/verify-installed.ps1 -Report $ReportPath -ReportSha256 $ReportHash -Mode candidate -Name $PackageName
$installed | Format-List
```

[Get-AppxPackage](https://learn.microsoft.com/en-us/powershell/module/appx/get-appxpackage) で実行ユーザーの登録を調べる。開発用登録を除き、区分、版、x64、導入された AppxManifest.xml と flow_app.exe の SHA-256 を確認する。失敗時はその試験結果を候補の証跡に結び付けない。成功時の PackageFullName を同じユーザーの WACK に渡す。出力の UnsignedMsixSha256 は署名前の原本を指す。署名済みコピーのハッシュや署名の有効性は別に確認する。スクリプトはインストール、信頼設定、WACK の起動を行わない。

## クリーン環境で残す証跡

1. 独立した Windows 11 x64 の試験機名、OS ビルド、DPI、インストール済みの前提環境、使用した SDK と WACK の版、パッケージのハッシュ、開始・終了時刻を記録する。開発用ツールや開発機の DLL に依存しないこと。共有 PC の証明書や既存アプリに変更を加えない。
2. 製品名と発行者が一致するテスト署名付きコピーを用意し、許可を得た専用環境でのみ信頼設定とインストールを行う。元の未署名 MSIX は保存する。標準ユーザーで起動、図の新規作成、保存、再読込、台帳の登録・下書き・復元・改訂を確認。試験ファイルはアプリの保管域と分ける。
3. キーボードだけの操作と Narrator の実際の読み上げで、主要な操作名、現在位置、ダイアログ取消と復帰、読取専用、エラーの区別を確認。100%、125%、高 DPI で切れと重なりを点検し、掲載画像の個人情報を目視確認する。
4. [WACK の公式手順](https://learn.microsoft.com/en-us/windows/uwp/debug-test-perf/windows-app-certification-kit)に従い、専用試験機の管理者端末で appcert.exe reset、続けて appcert.exe test -packagefullname にインストール済みの完全名、-reportoutputpath に新しい XML 保存先を指定する。全結果を残し、失敗・スキップは個別に理由と対応を記録する。
5. 旧版がある場合は上書き更新して保存物を再読込する。アンインストール後にも利用者の図、台帳、控えが変わらないことをファイルのハッシュで確認する。修正版が必要なら別の成果物として記録し、影響範囲を再試験する。

[Store のチェックリスト](https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist)は Win32 にプライバシー URL を求める。[MSIX のサポート情報欄の説明](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info)には本文を提供する方法もある。提出準備では公開 URL を用意し、ダッシュボードでも確認する。

## 試験の範囲　2026-12-21

- 試験用識別子を使用。Windows SDK で9ファイルの梱包と展開、全体および展開ファイルのハッシュ、製品版、対象CPU、依存DLL、権限、画像寸法を照合した。
- 署名前の試験用アプリを展開して、図の新規作成、保存、再起動後の再読込、台帳への登録、下書きと現行版の分離、履歴、バックアップ復元を検証。読取専用の外部図を開き、重複IDのある図を続けて開いた場合に元の図が残ることも確認した。
- #114 と組み合わせた版で、外部変更時に上書きを止めること、別名保存後に両方の編集が残ること、再起動後も編集内容が一致することを確認した。配布用ビルドで Rust ライブラリのソースパスを置換し、置換前の試験版の検出と置換後の再照合を確認した。
- Cargo 依存、Rust 標準ライブラリと[共通配色](../design/ThemeSources.md)の出典を収載。配色の原典に対応するライセンス20件と告知1件を照合。個別の再配布条件と許諾の最終判断は保留。
- verify-installed.ps1 は未導入時の拒否と模擬登録で試験。版が同じでも実行ファイルが違う場合、宣言、CPU、配布区分、バージョン、報告書のハッシュが一致しない場合に拒否することを確認した。
- GitHub のソース公開と Store 認定は別に管理する。試験用 MSIX は配布しない。
