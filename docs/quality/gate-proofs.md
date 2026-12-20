# 初期検査の発火記録

Windows x64 MSVC、2026-12-19。Rust の版は eng/rust-version。ローカルのみ。
python eng/measure.py による M1〜M8 の14件の入力と実測診断は [phase0.json](phase0.json)。

単一ゲート pwsh -NoProfile -File ./eng/check.ps1 の先頭で eng/proofs.py が本番検査関数に正例と次の違反を投入し、期待した規則 ID を照合する。作業木には違反を書き込まない。

| 対象 | 実際に拒否した例 |
| --- | --- |
| CNF-001 / 002 | FlowManager、同一ファイルの enum と struct |
| CNF-005 | allow(warnings) |
| CNF-006 | 表の行漏れ、重複定義、未定義の参照 |
| CNF-009 | std::time の import、env! |
| CNF-010 | 許可されない依存辺 |
| RS-016 | derive(Default) |

10件の発火を確認。整形、Clippy、Release の比較4例も成功。これは検査関数の発火記録。リモートでの実行・ブランチ保護・GUI・速度の検証は含まない。

## Issue #1

flow_storage の限定 import の正例、時刻の参照・中核のファイル参照・OpenOptions の反例を追加。
Windows x64 で python -B -X utf8 eng/conformance.py を実行し、反例計13件と規約検査の成功を確認。

## Issue #5

CNF-010 に完全固定していない依存と登録元の差し替えを拒否する反例を追加。
Windows x64 で python -B -X utf8 eng/conformance.py を実行し、計15件の発火を確認。

## Issue #33

Windows x64 で python -B -X utf8 eng/conformance.py を実行。flow_app のスレッド起動用 import の受理と、
同じ import の flow_review への混入、flow_app での時刻およびファイルの import を CNF-009 で拒否。反例計18件。
cargo test --offline -p flow_app で実スレッドによる差替え、読取失敗、取消、結果上限の3件が成功。画面と応答時間は未測定。
CNF-010 / ADR 0018。機能の追加と想定外の実行入口を eng/proofs.py で拒否する。
CNF-010 / ADR 0020。推移依存の版違いも graph で拒否する。
CNF-009 / 010、ADR 0024。キュー外の std 参照と異なる Windows 依存の解決先を拒否する。

## Issue #82

NeNeNib の操作密度に合わせた変更後、承認サンプルの旧版・新版を実ウィンドウで開いた。比較、次の変更、テーマの Frost / Azure 適用、前の変更の順に UI Automation で操作し、配置の選択を保って配色が変わることを確認。設定の幅は 700 DIP を境に単体テストで確認。

Windows x64、表示倍率125%、Release 版。UI Automation から「テーマ」を開き、25ベース・5アクセント・3操作を確認。Frost / Iris の適用、既定に戻してキャンセルした後の選択維持、Navy / Azure の再適用を確認。テストでは125通りの一意性と、各テーマの前景5色と背景4色でコントラスト比4.5以上を検査する。全画面のアクセシビリティ適合を保証する検査ではない。

## Issue #68

ADR 0025。flow_edit への std の導入と時刻の参照を CNF-009 で拒否する。flow_edit から flow_review と、flow_domain から flow_edit への依存を CNF-010 で拒否する。python -B -X utf8 eng/conformance.py で反例計27件と実際の依存グラフ、no_std 宣言の検査に成功。

## Issue #69

Windows x64（ビルド 26300）、Release。cargo test --frozen --release -p flow_edit で生成したテスト実行ファイルに --exact edit_session::scale::one_snapshot と --exact edit_session::scale::bounded_history を個別に指定した。各3回の独立したプロセスで実行し、PowerShell から実行中に Process.Refresh() と PeakWorkingSet64 を繰り返し読み、観測した最大値を MiB に換算した。

| 条件 | 1回目 | 2回目 | 3回目 |
| --- | ---: | ---: | ---: |
| タスク5,000件と経路4,999本の単一版 | 8.29 | 8.34 | 8.29 |
| 同じ図の中央のタスクを36回移動し、32回取り消す | 84.16 | 84.04 | 84.05 |

単体テストで取消後の位置が4回目の移動先に一致し、やり直しが32件残ることを確認。改名時は経路列を共有する。32操作を保持した試験のピークは約84 MiB であったため、M1 の履歴上限を32操作とした。プロセス全体の観測値であり、履歴単体の割当量やアプリの上限ではない。長い条件式、折れ点の多い図、描画資源を含む負荷は未計測。

## Issue #70

ADR 0027。CNF-010 の winsafe 機能は dwm、gui、shell に限定し、net の追加を拒否する反例も同じ集合から検査する。flow_app から flow_edit を呼ぶ。flow_view は編集履歴を所有せず flow_domain の Edit を通知する。

Windows 11 x64、125%、Release。テスト用の窓にポインターとキーのメッセージを送り、UI Automation の Invoke と Value パターンを併用した。購買申請の5要素と5経路を作成し、分岐条件と既定経路を確認。110% でタスクを再選択して比較へ移り、復帰後の選択・倍率・件数を照合。取消で4経路、やり直しで5経路。接続は Esc で中止。別の窓ではキーで開始とタスクを配置・接続し、空白名を拒否して入力を継続、新規の破棄確認は Enter でキャンセルした。[実画面](../design/Review-70.md)を参照。

日本語は確定済みの文字列と UI Automation で検証。実キーボードからの IME 候補選択と読み上げソフトによる操作は未確認。

## Issue #71

Windows x64、Release。cargo test --release --frozen -p flow_storage で36件成功。追加した10件は [bpmn/tests.rs](../../crates/flow_storage/src/bpmn/tests.rs) を参照。

- 白紙、未接続、5要素・5経路の購買申請を往復。日本語 ID、名称、特殊文字、改行、空の式、式言語、既定経路、文書順と明示順、矩形、端点と折れ点を Process 全体で照合。明示順がなければ新たに付けない。
- [固定試料](../../crates/flow_storage/fixtures/draft-v1.bpmn)を編集用に読み、再出力のバイト一致と、改名後の再読込を確認。
- 版違い、未知属性、追加名前空間、コメント、拡張要素、未対応の DI、比較結果の再出力を拒否。ID、参照、分岐順位、図形、XML 文字と容量の異常も対象。ファイルの置換や再起動は #72 で検証する。

## Issue #72

Windows 11 x64、125%、Release。ファイルごとの対話は UI Automation と対象ウィンドウへの Win32 メッセージで操作した。サンプルと確認画面は [画面設計](../design/README.md#m1-の保存画面) に収載。

- 白紙から購買申請を5要素・5経路で作成。条件を100万円から50万円へ変更し、取消・やり直しでそれぞれの金額を確認。保存して終了し、別のプロセスで読込。別名保存の直後は全バイトが原本と一致し、コピーの条件を80万円に変更して保存した後は金額だけが変わった。
- 保存取消で未保存の図を保持。再開後の改名と上書き、取消とやり直しによる保存表示の遷移、追加タスクの採番、保存して新規作成、保存して終了を確認。外部更新を模したコメント追記後の保存は原本バイトを変えず、変更を別名保存できた。未対応文書の読込失敗でも編集中の図を保持した。
- flow_storage の一時ディレクトリで既存名への新規作成、存在しないフォルダー、ロック、外部更新を検証。flow_edit は欠番と再開時の履歴、flow_app は保存中の変更と遅れた完了通知、flow_view は確認ボタンの分離と当たり判定を検証。CNF-009 に書込用 import の場所を保護する反例を2件追加。

## Issue 89

Windows 11 x64、125%、Release。UI Automation と対象ウィンドウの Win32 メッセージで確認。[テーマ一覧](../design/Themes-89.png)・[検索と試し表示](../design/Tokyo-89.png)。

- 未設定の Navy からページを往復し、矢印で abyss を表示。Esc で Navy に戻った。「Tokyo N」の4候補から tokyo-night を選び、ポインターで Iris を指定。適用後に終了し、別プロセスで同じ指定を確認。「既定に戻す」の取消で指定を維持し、適用で Navy の標準色に戻った。
- 最長の vscode-high-contrast-light を検索した際の末尾の欠けを修正。再ビルドして検索欄の全文、クリア、文字入力による nord の標準色の選択を確認した。
- テストは全126名での完全一致優先と756通りのポインター選択、保存名の往復、前景5色と背景4色のコントラスト比4.5以上を確認。保存失敗時の選択保持と不正な設定は単体で確認。全画面のアクセシビリティ適合を保証する検査ではない。
- HTML の見本の色は Rust の Theme から書き出した。スクリプトに番号1〜756を渡し、表示番号・背景・強調色を照合した。CNF-010 に設定用 winsafe への余分な機能の追加を拒否する反例を追加。

## Issue 73

Windows 11 x64、125%、Release。対象ウィンドウの UI Automation と Win32 メッセージからファイル選択を含む操作を確認。[取込範囲](../adr/0031-external-bpmn.md)。

- [外部図](../design/Import-73.png)の approval-old.bpmn を開いた。4工程・3経路。「申請」を「購買申請を作成」に変更し、通常の「保存」で新しい名前を指定。保存済み表示、開き直したときの名称と件数、原本のハッシュ一致を確認した。単体では別名保存と再読込後の Process 全体、同名保存の拒否、原本の全バイト一致を検査。
- [読取専用](../design/ReadOnly-73.png)の external-custom.bpmn で属性の警告、工程の選択、拡大を確認。F2、Delete、矢印と配置キーで図は変わらず、支援技術にも保存・別名保存・削除・タスク・接続を無効と表示した。duplicate-task.bpmn と purchase-old.bpmn の読込はそれぞれ ID 重複と座標不足を表示。直前の図、選択と倍率を保持した。
- 単体では複数プロセス、DI なし、参照不正、名前空間と属性、コメント、拡張、図の参照、読取専用のドラッグ・キー操作・直接保存要求、診断前の取消履歴も検査した。実機確認はリポジトリ内の試料で行い、特定ベンダーの出力一般には広げない。
