# #169　MIWG 基本図の BPSim 名前空間宣言

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/169)・[ADR 0096](../adr/0096-miwg-reference.md)

ED-055、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 資料と調査

[BPMN MIWG 試験集 Reference](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) から A・B 系の8件を固定コミットで取得。D の manifest.csv にハッシュ、#168 の set.exe で DocumentFile::open、保存可否と原本不変を調べ baseline.txt に記録した。MIWG の認定や全試験実施を意味しない。

| 試料 | 変更前 | 調査と結果 |
|---|---|---|
| [A.1.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.1.0.bpmn) | 読取専用 Extension | 5工程4線。宣言を除いた試験用コピーが Import。対応後に原本も Import |
| [A.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.2.0.bpmn) | 読取専用 Extension | 8工程9線。宣言除去で Attribute、さらに × 非表示を除いたコピーは Import。対応後の原本は Attribute |
| A.2.1 | 読取専用 Extension | 8工程11線、拡張55件。再確認でも保存拒否 |
| A.3.0 | InvalidSource 44行 | 境界イベントを含む |
| A.4.0、A.4.1 | ProcessCount 22行、8行 | 複数プロセス |
| B.1.0、B.2.0 | ProcessCount 19行、47行 | 複数プロセス |

## 実装と試験

- ADR 0031 と照合。flow_domain の Declaration に宣言の有無を保存。flow_storage の XML 境界でルートの bpsim の正確な URI を認識。出力と外部照合は同じ宣言を求め、別の束縛、未知の属性や要素を保護する。製品の依存と外部スキーマ変更なし。初回のソース検索で PowerShell のワイルドカード指定が失敗しファイルとディレクトリを個別指定した。
- cargo fmt -p flow_domain -p flow_storage → cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py、違反例32件。cargo build --locked -p flow_app --bin flow_app、cargo test --locked -p flow_storage --lib -- bpsim_namespace modeler_platform qualified_ message_refs_reject optional_label_bad 12件合格。通常の編集、再開、宣言の有無、再束縛、独自属性・要素、式と参照の保護を確認。オフライン、低優先度、1ジョブ・1スレッド。
- D の set.rs で影響する3件を確認。A.1.0 の ISO-8859-1 宣言の原本を trial.rs で別名保存し Native 再開、bpmn-moddle で23 ID・図上9件、名称・経路数・宣言を確認。警告なし。厳密比較の差を diff.rs で確認。外部再保存で明示したタスクの既定値が省略され、フォント 11.0 が 11 になる。試験の期待値だけ調整し normalized.rs で全体一致、BPSim 宣言保持と原本ハッシュ不変。A.1.0 と A.2.0 の原本、A.1.0 の Flow 保存と外部再保存、XSD 計4件合格。Direct2D で A.1.0 を1280×720、680×420で確認。5工程が横並びで表示、縮小画面の長い ID は一部のみ表示される。
- BPSim の中身や独自の名前空間一般、実行、複数プロセスは未対応。別名保存時の Flow 名前空間への変更と図形 ID 再生成は ADR 0031 と同じ。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/169-miwg に保持し、統合・必要反映後に整理する。
