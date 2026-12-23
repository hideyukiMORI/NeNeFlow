# テキスト注釈と無向関連の作図・編集

2026-12-23 JST　[#413](https://github.com/hideyukiMORI/NeNeFlow/issues/413) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0192](../adr/0192-annotation-authoring.md) · [操作手順](../../README.md#テキスト注釈を置いて工程と結ぶ) · [受入表](process-modeling-206.md)

PM-001・002、ED-003〜008・036・069・083・103・140、FR-010、ARC-001・002・008・010、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #416](https://github.com/hideyukiMORI/NeNeFlow/pull/416) の 1ab4e3c。手元702件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51306884634) が成功し main 同期済み。

## 調査・変更

- [既存のプレーン注釈と無向関連](text-annotations-150.md)は Artifact として工程・順序フローとは別に保存できる。flow_domain に配置、本文、サイズ、無向関連の編集を追加。移動と削除は既存の操作を拡張。flow_edit で採番と履歴を管理する。保存形式と依存に変更なし。
- 設計相談は架空例のみで design プラグインの design-critique を適用。Canvas が利用できず文章で確認。専用の関連付け、候補の強調、矢印のない点線、Enter 改行・Ctrl+Enter 確定、Shift＋矢印、右下24×24の判定を採用。Esc は既存の入力と同様に未確定分を破棄する。
- flow_view の12言語に[注釈の配置と関連付け](../design/Note-413.png)を追加。[本文欄](../design/NoteText-413.png)だけ複数行を受け付ける。貼り付け時に CRLF・CR を LF に変換し、キャレットの行に合わせて最大5行を表示。ポインターの位置とアクセシビリティの領域も同じ寸法にする。点線の解除、注釈の削除は確認を経る。工程側の削除は従来どおり注釈を残す。

## 試行と確認

1. 編集の分岐追加で行数超過。AnnotationEdit としてまとめた。テストの複雑さと画面の行数・複雑さ超過、入力案内の未使用を解消。削除と ID 再開の試験、入力・選択・描画の処理を分離した。低優先度・各1並列で対象3クレートの cargo fmt、cargo clippy --locked --all-targets -- -D warnings、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。
2. cargo test --locked -p flow_edit annotation の6件、flow_view の input::、tool::、editor::pointer、editor::keyboard、modal:: の57件成功。本文に日本語と絵文字を含む行の選択、置換、上下移動、取消、1行欄との区別を検証。保存時の既定値、入れ子、未対応図の保護、比較、印刷を含む flow_edit・flow_storage・flow_view の annotation 計20件成功。件数は実行ごとで重複を含む。
3. D:/NeNeFlow/outputs/413-annotations に架空の2工程と順序フローを白紙から作図。T で配置、F2 で3行に更新、16×10移動、右下をドラッグして200×86から236×106へ変更。A で候補を選択。クリックとキーボードの両経路で関連を作成。線の解除まで6手取り消し、5手再実行して関連付きの状態に戻ることを確認。本文変更は注釈差分1件、新規注釈と関連は要確認2件。別名保存と再開、注釈削除と取消、原本のバイト不変。印刷 HTML の本文、記号のエスケープと無向の点線1本を確認。
4. [既存の外部例](../../crates/flow_storage/fixtures/annotated-shipping.bpmn)のコピーに text/plain と None を明示し、工程側の端点を中央からずらした。注釈の移動で両端を引き直す実装を見直し、折れ点がある場合は注釈側の端点だけを更新。本文編集・移動・サイズ変更・別名保存・再開後に元の始点・折れ点・両端の図形参照・明示値を保持し、3手取消と原本保護を確認。台帳の初版、下書き、確定、旧版復元、バックアップから新規復元・再開で全件とバイトが一致。
5. bpmn-moddle は associationDirection の省略に文字列 None を返さず undefined となった。Semantic.xsd の既定値 None を確認。省略を検査するよう試験側を修正し、本文、両端、工程数、DI の位置とサイズ、線を照合。4出力とも再保存警告0、Flow の再取込は Import、比較差分0。再編集と解除、再開、取消後も外部ファイルのバイト不変。前後と外部往復、外部例の18ファイルが BPMN20.xsd に適合。
6. Direct2D で日本語1180×720・700×590、英語960×640の150%、ドイツ語680×420を確認。入力2行目の先頭の文字位置、候補の強調、点線の選択を確認した。点線で改名の案内が出たため解除に修正。点線選択と最小画面での入力欄とボタンの試験を追加し flow_view annotation 4件成功。最終描画4条件で XML、印刷 HTML のハッシュが先の検証と一致。

## 制限

配置編集のできる単一プロセス直下のプレーン注釈と工程からの無向関連が対象。入れ子、複数プロセス、データ関連付き等の配置固定図での作図、有向関連・補償関連、関連線の折れ点の直接編集は未対応。入力は既存の16 KiB 制限。実機での IME、クリップボード、物理キーやプリンター出力は未確認。必須検査、Ready 後の CI、統合結果は PR と親の履歴で追跡する。
