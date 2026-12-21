# #240　単純なデータ入出力を持つ外部図の別名保存

2026-12-22 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/240)・[ADR 0165](../adr/0165-data-link-import.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-082 / 112 / 113、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_domain の Process で工程内項目と関連の順序を保持、ID の再利用を防止。関連のある図は改名のみ。flow_storage は sourceRef、targetRef、図形参照の有無、宣言と平面の順序を保持し、外部照合と再読込の一致を要求。flow_view は印刷の点線と矢印に同じ経路を使用。旧読取専用例を保存対象に移し、未知の属性・子、入出力仕様、不正参照、変換と代入を保護する試験を維持。
- 開発中の rg のワイルドカード指定はディレクトリ検索に修正。進捗集計で git rev-parse に複数の参照を渡して失敗し、個別の git log と git rev-list で再確認。アプリの cargo check、保存20件・表示1件、Clippy、規約検査、ビルド成功。編集の単体フィルターは0件。下記の外部試験で EditSession を検証。
- D:/NeNeFlow/outputs/240-data-link-import/ の verify.rs と verify.mjs。form は [基準図](../../crates/flow_storage/fixtures/data-links.bpmn)、named は項目名と明示した出力元、implicit は図形参照省略。原本の上書き拒否、移動・削除の拒否、工程改名、取消・再実行、差分1件、別名保存と再読込を確認。印刷用 HTML の矢印2本と全座標を照合。bpmn-moddle の参照解決と再出力で3例とも差分0件。XSD 9件成功。
- 最終点検で Semantic.xsd の tActivity の宣言順を確認。出力後に入力がある不正な図を保存しない検査を追加。保存10件、Clippy、規約検査（負例32件）、ビルドと上記3例の外部照合・XSD 9件成功。実紙印刷、関連自体の編集、全体検査、統合、公開は未実施。

```powershell
cargo check --locked -p flow_app
cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib --no-fail-fast -- data_links_ data_review_ data_collection_ data_store_refs_ plane_order names_only_ flow_refs_ no_empty_or_unpositioned_preview
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage --lib -- data_links_
cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings
cargo build --locked -p flow_app --bin flow_app
```
