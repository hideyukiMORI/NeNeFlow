# 入出力集合の編集、項目の所属と対応先

2026-12-23 JST　[#402](https://github.com/hideyukiMORI/NeNeFlow/issues/402) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0186](../adr/0186-io-sets.md) · [項目](../design/IoMembers-402.png) · [対応先](../design/IoPeers-402.png) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・114〜118・129〜134、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #401](https://github.com/hideyukiMORI/NeNeFlow/pull/401) の 169633c。手元662件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51278920172) 成功、#400 終了、main 同期、試験用 exe・pdb・生画像の整理を確認。

## 設計と変更

- [ADR 0166](../adr/0166-task-io.md) と [0168](../adr/0168-io-rules.md) の仕様を前提に、flow_domain・flow_edit に Edit::ChangeIoSet を追加。既存の IoSpecification::new で毎回検査する。最初の項目を作ると両方向の集合ができる。複数集合がある方向でも、対象を選べばその集合に新しい項目を作れる。既存項目の追加・解除、任意と実行中、逆方向の集合との対応は独立した操作。所属解除はその集合の任意と実行中指定も除く。最後の所属・集合、対応の残る集合を保護。スキーマ・依存変更なし。
- design プラグインを有効にした Claude をバックグラウンドで起動し /design:design-critique に架空の例で相談。Canvas による画面共有は利用できず、文章で助言を得た。方向と番号、戻る操作と選択維持、件数表示を採用。集合の ID・名前は省略可能なので警告は出さず「未設定」「名称なし」と番号で示す。必須・任意・実行中は文字で示し、値の単体・集合の指定は従来の項目属性に残した。
- flow_view は F7 から「入出力集合」か S。集合を選び項目と対応先のタブを切り替える。対応先の宣言に ID がなければ初回参照時にのみ補い、逆向きは自動で設定しない。12言語で表示。選択後の仕様変更、保存中、読取専用を検査する。詳細手順は [README](../../README.md)。

## 試行と検証

BelowNormal、ビルド・試験各1並列。D:/NeNeFlow/outputs/402-io-sets/ に試験記録を保管。

1. `cargo test --locked -p flow_edit --lib -- io_sets:: parameters:: connected_parameters_change` は8件成功。Clippy で集合更新の関数長、判定の引数数、試験2件の複雑度を指摘され、IoSetTarget の共用と試験の分割後に3件を再確認。他工程・逆方向・存在しない項目、重複採番、最後の所属、匿名集合の初回参照、複数所属、両方向別の解除、同値・取消を検査。
2. 画面実装時にアクセシブル名の取得に選択状態の処理が重複し、コンパイルエラーを修正。操作振分け・描画・モーダルの処理を分割。`cargo test --locked -p flow_view --lib -- parameter_panel modal:: action:: accessible:: store_picker language::` は40件成功。試験の複雑度指摘は、分割後も11で、参照取得の共通化だけでは解消せず、指定解除と追加操作に分割して解消。対象4件と再分割した1件を確認。最後に仕様変更後の改名拒否、複数集合と表示言語の4件も成功。固有の画面試験は41件。
3. `cargo fmt`（flow_domain・flow_edit・flow_view）、`cargo clippy --locked -p flow_domain -p flow_edit --no-deps --tests -- -D warnings`、`cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings`、`python -B eng/conformance.py`（違反例32件）、`cargo build --locked -p flow_app --bin flow_app --message-format=json` 成功。
4. preview.rs で Editor・Controls・EditSession にキーと押下・解放座標を渡し、通常・ユーザー・手動タスクを白紙から作図。オブジェクトとストアの関連線を保ち、入力の通常受付と代理申請、出力の結果通知と代理人通知を作った。申請書は両方に所属、代理申請では任意かつ実行中、委任状は代理申請のみ。代理申請から結果通知、代理人通知から代理申請を指定。臨時集合の削除中止と確定を含め13手または14手を取消・再実行。比較は TaskIo 1件、確認待ち・配置・データ変更各0。別名保存・再開でモデル一致、再開後の集合追加で IoSet_4 を採番して取消。原本バイト列の不変、印刷 HTML の工程名と開いた矢印2本を確認。
5. Direct2D オフスクリーンで日本語1180×720の所属、700×590の対応先、英語960×640の150%表示を確認。ドイツ語680×420で案内の省略を確認し、複数集合時の文言を12言語とも追加先の選択案内に修正。hint.rs で再開し全文表示・操作可否を確認。実ウィンドウ下限未満でのパレットの密集は既知の制約。日本語画像2点はハッシュ照合して収載。

## 外部往復と原本保護

verify.mjs・verify.rs と .NET XmlDocument を使用し、外部再保存時は外部の名前空間に変更した。bpmn-moddle は4図で警告0、両端・経路、集合・項目と対応関係の参照を解決。

| 試料 | 代理人通知の追加指定 | bpmn-moddle の再保存 | .NET 再保存 |
| --- | --- | --- | --- |
| compact・scaled | なし | 取込、差分0 | 取込、差分0 |
| full | 実行中 | inputSetRefs が whileExecutingOutputRefs より先に出て XSD 違反 | 取込、差分0 |
| side | 任意 | inputSetRefs が optionalOutputRefs より先に出て XSD 違反 | 取込、差分0 |

[前回と同じ順序違反](io-rules-366.md)の2件は構造による読取専用、仕様の書出し拒否、確認待ち1件。規格外の並びを自動変更していない。適合6件は既存仕様・関連線が一致。匿名の第1集合を改名して取消、保護された第2集合の削除拒否、上書き拒否、別名保存と再開を確認。全8件で外部原本は不変。変更前後8件・外部6件・再編集6件、計20件が .NET XmlSchemaSet と BPMN20.xsd に適合。台帳に変更前の版を登録、更新を下書きから発行、旧版を下書きに復元。バックアップから別台帳に復旧し記録とバイト列が一致。

実ウィンドウの物理キー・IME・読み上げ・実機印刷・話者確認は未実施。項目がない仕様の単独作成、データ型、変換・代入、関連の端点・経路の再編集などは残る。必須検査と統合結果は PR と親 Issue に記録する。
