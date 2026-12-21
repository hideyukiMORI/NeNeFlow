# #182　外部図の標準反復・逐次と並列の複数インスタンスを区別して保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/182)・[ADR 0109](../adr/0109-loop-markers.md)

ED-068、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_domain の ActivityLoop、LoopKind、LoopMarker で反復の ID・属性の有無と見た目を表現し、採番に反映。flow_storage の XML 境界で工程直下の要素を認識し、既存の真偽値正規化を適用。outgoing の後、内訳の前に書き戻す。flow_review は反復指定の違いを要確認とし日本語で説明。flow_view の LoopLayout を画面・印刷で共有。標準は円弧の矢印、逐次は横3本、並列は縦3本。極小の図形では省略。折りたたみ時は＋を左に寄せる。根拠は [OMG BPMN 2.0.2 図10.46〜49](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=219)。

## 試験

- Claude を非表示で起動し /design と Canvas を指定。週間上限（次の1時まで）で助言なし。cargo fmt -p flow_domain -p flow_review -p flow_storage; cargo clippy --locked -p flow_domain -p flow_storage -p flow_review --no-deps --tests -- -D warnings は成功。画面追加後の Clippy で描画呼出漏れと SVG 63行を検出。呼出を追加し見出し処理を分離。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py と cargo build --locked -p flow_app --bin flow_app 成功。
- [自作図](../../crates/flow_storage/fixtures/loops.bpmn)は isExecutable を 0 として外部入力を試験。Import → 別名保存 Native → bpmn-moddle 10 で警告なし、30 ID・図形と線12件。3か所の参照と真偽値を検査し、外部再保存後も Import、モデル一致。3ファイルの XSD 合格。展開と折りたたみの両方で編集再開・再保存・復元に成功。
- [MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) で逐次1・並列2（折りたたみ1）・標準1。[bpmn-js copy-paste](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) で内側に逐次1。いずれも読み取り専用、再開・保存を拒否。3原本のハッシュ一致。
- first で [109%の実画面](../design/Loops-182.png) と40%の折りたたみで記号を確認。印刷用 SVG も展開時3件、折りたたみ時1件で＋の中心380と並列の中心400を分離。40%で反復工程の作業名が消えたため、反復時だけ文字領域の下限を14にし second で省略名と選択時の全文を確認。他4枚の画像ハッシュ一致。公開図は100%・64%で確認。密集した図ではイベント名の重なりが残る。入れ子の注釈は未表示。
- 変更後の fmt、Clippy、規約検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- loop_markers global_calls call_activity boolean_attributes subprocess_ nested_review typed_tasks_print explicit_references timer_event。42件と違反例32件成功。条件・追加属性・二重指定・不正値の保護、採番対象、改名と折りたたみ、比較と印刷を確認。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/182-loops に保持し、統合・必要反映後に整理する。
