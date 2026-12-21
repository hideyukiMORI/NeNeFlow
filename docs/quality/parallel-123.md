# #123 並列分岐・合流の検証記録

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/123)・[対応範囲](../BPMN_COVERAGE.md)・[ADR 0050](../adr/0050-parallel-gateway.md)

## 範囲と判断

- 基点は v1.0.0（3a3a6b7）。公開済みのタグを維持。仕様・現在地・規約・ADR と OMG BPMN 2.0.2 §2.2、表2.1、§10.6.4、§13.4.1 を照合。開始・終了・タスク・排他の4種だった。既存の未完了課題は翻訳と配布準備。許可を受けて #123 を作成。GitHub 連携からは 403 で、gh issue create を使用。origin/main と照合後、feat/123-parallel-gateway で単独作業。権限の異なるシェルでの Git 照会は所有者側で確認し、パターンで読めなかったファイルは実パスで再確認。
- ED-003〜009、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-011 / 012、QLT-008 / 012 / 013、CNF-002、GIT-001〜004。waiver なし。新しい依存・保存形式・実行エンジンの追加なし。
- flow_domain の工程型、接続・条件規則を拡張。flow_edit は Gateway の採番を共有。flow_storage の XML 読取・書出、flow_review の比較文言、flow_view の作図、キー5、ヒット判定、12言語の表記、比較表示、印刷用 SVG を更新。並列の接続は通常の FlowSource::Node。条件可否と既定判定はドメインで共通化し、開始イベントにも条件欄を出さない。記号の座標はツール・画面・印刷で共有し、記号のない工程には線を返さない。
- 既存の作図ツールに1行追加。Claude を非表示で起動して /design と Canvas による視覚共有を指定したが週間上限で助言なし。既存部品と実描画で調整した。

## コードの検証

他作業への負荷を抑えるためオフライン、低優先度、Cargo 1ジョブ、試験1スレッド。以下は実行順の要約。同一試験の再実行を除くと編集6、保存・比較6、表示・印刷6の計18件が成功。

```powershell
cargo fmt -p flow_domain -p flow_edit -p flow_view -p flow_storage -p flow_review
cargo check --locked -p flow_app --bin flow_app
cargo build --locked -p flow_app --bin flow_app --message-format=json
cargo test --locked -p flow_edit -p flow_storage --lib -- parallel_ v1_fixture_stays_readable purchase_round_trips removing_a_gateway
cargo test --locked -p flow_view --lib -- parallel_ every_language_has_unique_metadata print::tests
cargo test --locked -p flow_storage --lib -- parallel_is_distinct
python -B eng/conformance.py
cargo clippy --locked -p flow_view -p flow_domain -p flow_edit -p flow_review -p flow_storage --no-deps --tests -- -D warnings
```

初回 build 14.16秒。D側の小さな Rust 試験プログラムを rustc で同じビルドのライブラリに接続。白紙の EditSession から7工程・7経路、折れ点4つを作成。write_bpmn で[出荷図](../../crates/flow_storage/fixtures/parallel-shipping.bpmn)を書き、再読込したモデルと照合した。

最初の Clippy は保存試験の複雑度16が上限10を超えた。読込ヘルパー、往復、外部保護に分割し、cargo fmt -p flow_storage、cargo test --locked -p flow_storage --lib -- parallel_shipping parallel_external の2件と同じ Clippy が成功。表示調整と共通判定の変更後、以下を実行し成功。

```powershell
cargo fmt -p flow_domain -p flow_view
cargo test --locked -p flow_edit --lib -- gateway invalid_references_conditions changing_the_default condition_text
cargo test --locked -p flow_storage --lib -- parallel_shipping parallel_external purchase_round_trips
cargo test --locked -p flow_view --lib -- parallel_ print::tests
cargo clippy --locked -p flow_view -p flow_domain -p flow_edit -p flow_review -p flow_storage --no-deps --tests -- -D warnings
cargo build --locked -p flow_app --bin flow_app
python -B eng/conformance.py
cargo fmt -p flow_storage -- --check
cargo test --locked -p flow_storage --lib -- parallel_explicit_refs
cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings
```

- 再ビルド4.60秒。規約検査は negative proofs 32件成功。これはリポジトリ規約の検査。BPMN 規格への適合判定には使わない。
- 改名、削除と履歴、条件付き経路の付替え拒否、既定と送出順の拒否、既存の排他条件、旧形式サンプルのバイト一致、分岐2出力と合流2入力、特殊文字の往復、同じ ID での排他と並列の比較保留を確認。外部名前空間の同形図は取込。default、gatewayDirection、並列の出口条件、明示的な入出力参照は読取専用となる例を確認。
- 印刷用 SVG の＋と×を座標で区別。12言語で作図文言の空欄と識別情報の重複を検査。幅と高さの組 680×420、839×443、840×444、960×540、1280×800 でツールの上下限、行の重なり、最下部の位置を検査。

## Windows 上の操作と描画

試験用プロセスだけを非表示で起動し、その PID の UI Automation とウィンドウメッセージを使用。125%（120 DPI）、クライアント857×691ピクセル。

1. 並列分岐・合流の操作名と領域を確認。出荷図を開き、次へ2回で Gateway_1 を選択。F2 相当で「同時に確認」に変更し別名保存。XML と元ファイルのハッシュを照合。
2. 別プロセスで開き直して改名結果を確認。5、Enter 相当で Gateway_3 を追加し工程が7→8、取消で7、やり直しで8、再度取消で保存済み7に戻った。ディスク上のファイルは不変。
3. 共通判定を反映したビルドで再読込。試験スクリプトの文字列置換が引用符を崩した初回は結果なし。修正後、並列の Flow_2 では条件式と既定経路がなく、タスクの Flow_4 では条件式のみが表示された。正常終了。
4. 試験用の描画プログラムから実装の Painter を呼び、描画バッファを PNG に記録。日本語100%の1280×720と680×420、英語125%の680×444相当を確認。初回は日本語の末尾が省略され、アイコンと文字の余白を調整。再出力し日本語は最小幅まで全文を確認。[出荷図の画面](../design/Parallel-123.png)は通常幅。英語の狭いツール欄は末尾が省略されるが、選択時の種類欄には Parallel gateway と表示される。

## XML Schema との照合

OMG 公式 XSD の直接取得は Web で取得不能、PowerShell でも Cloudflare に拒否された。Python の lxml は未導入。[bpmn-io が公開する XSD](https://github.com/bpmn-io/bpmn-moddle/tree/main/resources/bpmn/xsd) を D 側に取得し、参照先が同じディレクトリの5ファイルに収まることを確認した。.NET XmlSchemaSet.Add の最初の呼出しでは PowerShell の null が空の名前空間として扱われた。下記のように明示して4名前空間をコンパイル。出荷図と別名保存した並列出荷.bpmn の両方が末尾まで成功。公式原本とのバイト一致や任意の BPMN への適合を示すものではない。

```powershell
$settings = [System.Xml.XmlReaderSettings]::new()
$settings.ValidationType = 'Schema'
$settings.XmlResolver = $null
$settings.Schemas.XmlResolver = [System.Xml.XmlUrlResolver]::new()
$null = $settings.Schemas.Add('http://www.omg.org/spec/BPMN/20100524/MODEL', (Resolve-Path -LiteralPath "$out/moddle/BPMN20.xsd").Path)
$settings.Schemas.XmlResolver = $null
$settings.Schemas.Compile()
if ($settings.Schemas.Count -ne 4) { throw 'Expected 4 schemas' }
foreach ($file in 'crates/flow_storage/fixtures/parallel-shipping.bpmn', "$out/並列出荷.bpmn") {
    $reader = [System.Xml.XmlReader]::Create((Resolve-Path -LiteralPath $file).Path, $settings)
    try { while ($reader.Read()) {} } finally { $reader.Dispose() }
}
```

| ファイル | SHA-256 |
| --- | --- |
| parallel-shipping.bpmn | F97AB691348DB8DB15782A7EAB81B8354017D9CE1AD997D879894CF7F1AF42AA |
| Parallel-123.png | 8CCF12CC245CB58B8AC7B41397E9783E28540C796FABE86D09A8EDD219D05EDF |
| BPMN20.xsd | 4C5E3D2C8E14C9E51CD0FC9F857AB9F53D761D04BA405BE0E652EFE8953204A7 |
| Semantic.xsd | AA37542753E49D53838FC91DA3581CF2DE28DABD0244CE71ACE1BAAA707FDADC |
| BPMNDI.xsd | 1BFAAB6A1E3B4184055100B15D1404E3414601FD47768FEB7E932B4CD49FE77F |
| DC.xsd | B325CD3C0D03628D5A4E10F78A1E8816B4344A2B35C459B4F5CA1A9C71097590 |
| DI.xsd | 62FA0D89138AC5DE62152061BE07C899A74E7B983C0486DC6803113E1A5F94A2 |

## 収録前の照合

git diff --check で空白エラーなし。変更した案内・仕様・ADR・検証記録など8ファイルで、ページ内の見出しを除くローカルリンク229件の参照先を確認。D側の XSD 5点を Get-FileHash で記録と再照合した。

## 外部図のタスク種別

2026-12-21、9c028c6 で並列と未対応タスクを混在させた。出荷図の targetNamespace を urn:example:shipping に変えた図を基準に、下記の6ファイルで XML Schema 検証に成功。前述の XSD を使用。DocumentFile::open の前後で6件ともファイルのバイト列は不変。元の出荷図も Native で7工程7経路を確認した。

| 外部図の変更 | 結果 |
| --- | --- |
| 名前空間のみ | Import、7工程7経路 |
| Task_1 のタグのみ serviceTask | InvalidTarget、12行5列 |
| Task_2 のタグのみ userTask | InvalidTarget、13行5列 |
| 上記の両方を変更し、名称を「在庫を照会」「与信を承認」に変更 | InvalidTarget、12行5列 |
| 混在例の userTask に potentialOwner を追加 | InvalidTarget、12行5列 |
| 混在例の serviceTask に implementation を追加 | InvalidTarget、12行5列 |

後半の2例が失敗する理由は、追加属性や担当候補を取り扱う前に接続先の型で拒否されるため。ID は存在しても XML 境界の Element::named がこの2種を工程と認識しない。対応を広げるときは、許可された表現だけを取り込み、未対応の担当候補や実装設定を捨てて保存できないことを別途検証する。入力、比較ログ、調査プログラム、配置案と調査記録は D:/NeNeFlow/outputs/task-types-design に保管。次の取込試験の前後比較まで保持する。

## 残る確認

実際の読み上げ、物理キー、紙への出力、他社製品での編集往復は未確認。対象検証までで、Ready 前の pwsh -NoProfile -File ./eng/check.ps1 は未実行。PR・統合・次版公開は別途。統合前の再現用に $out = D:/NeNeFlow/outputs/123-parallel を保持。試験用描画ソース、実行ファイル、保存結果、XSD とログは統合・反映後に整理する。追加 worktree なし。
