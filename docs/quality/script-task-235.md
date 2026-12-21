# #235　スクリプトタスクの取込・比較

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/235)・[ADR 0160](../adr/0160-script-task.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-108、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_domain の Script に本文と形式の有無を保持。flow_storage で要素の省略・空・改行・CDATA・実体参照を確認。本文の重複や未対応の子を含む例は保存を許さない。未対応例に使っていた scriptTask を complexGateway に変更。flow_review で形式と本文を別々に比較。flow_view の12言語と画面・印刷用記号を追加。実行機能は持たない。
- 保存25・編集2・比較2・表示5件、Clippy 成功。規約検査で RS-016 違反があり、Default の自動導出をやめ初期値を明示。修正後、規約検査（負例32件）、保存4件、domain と storage の Clippy、アプリのビルド成功。
- D:/NeNeFlow/outputs/235-script-task/ の verify.rs、verify.mjs で3例を確認。印刷内容の部分一致検査が画面の変数 summary に誤反応。試験用語の一括置換が resume にも及び試験コードのコンパイルに失敗。試験側の識別子を戻し、固有の文字列で再試験。原本の上書き拒否、取込、改名、取消・やり直し、変更1件、再読込、印刷に本文なし、bpmn-moddle 外部再保存後の差分0件、XSD 9件成功。画面外の Direct2D 描画で full、compact、scaled の記号と選択表示を確認。小画面では改行あり。#233 時点で /design の利用枠上限のため外部助言なし。パレット配置、本文の編集、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_edit -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_view -p flow_review -p flow_edit --lib --no-fail-fast -- script_task_ typed_tasks_ business_rule_ activity_default_ every_language_ task_name documentation_ event_expression timer_ unsupported_external_details
cargo test --locked -p flow_storage --lib -- script_task_ activity_default_round_trip
cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
cargo build --locked -p flow_app --bin flow_app
```
