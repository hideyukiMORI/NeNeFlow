# タスクの基本入出力仕様を比較する

2026-12-23 JST　[#364](https://github.com/hideyukiMORI/NeNeFlow/issues/364) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0167](../adr/0167-task-io-review.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-112・114・115、ARC-001・002・008・010、RS-002・012、QLT-001・012・013、GIT-001〜004。適用例外なし。基点は [PR #363](https://github.com/hideyukiMORI/NeNeFlow/pull/363) の 0929f4f。前件は手元573件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51199169311) 成功後にマージ。受入表へのリンク修正後、push 直後の PR 照合が不一致だったため再照合し、最終 HEAD で検査した。main の一致と #362 終了を確認して検証用の exe・pdb を整理した。

## 実装と検証

flow_review の照合済みノードのうち、同じ所属のタスクに対して旧版と新版の入出力仕様を比較する。仕様の違いはタスク単位で1件。片側のみは対応確認待ち。flow_view の番号を既存のタスクに割り当てる。保存処理、製品依存、スキーマの変更なし。

- Clippy で変更分類とレポート出力が各65行と64行になり上限60行を超過。共通定義の分類と入出力の表示を個別の関数に分けた。下記の対象検査は保存側11件・表示側2件、Clippy、規約検査（負例32件）、アプリのビルド成功。
- 項目名、集合名、集合指定、仕様 ID、参照順、空集合追加がそれぞれ1件。明示した false と省略は保存上の差を残して比較0件。片側だけは旧新の両向きで各1件の確認待ち。タスク名、位置、仕様の同時変更で図上の番号が1〜3、次の工程は4。配置を除くと1〜2、次の工程は3。
- D:/NeNeFlow/outputs/364-task-io-review/ の verify.rs で [#362 の minimal と multiple](task-io-362.md) の保存図と外部再保存図を照合。各0件。外部再保存図の出力集合に「検査結果」と付けたコピーはそれぞれ1件で、配置除外後も旧新の違いを表示。4つの比較記録を同じ場所に保管。原本のバイト列は不変。コピー2件の XSD 検査成功。
- 仕様の比較は解決済みの基本項目に限る。集合の条件、変換、代入、タスクの新規作図からの入出力設定や実機での読み上げは別途検証する。最終コミット、手元の必須検査、CI、統合先は #364 の PR に記録する。

```powershell
cargo fmt -p flow_review -p flow_view -p flow_storage
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- task_io_ data_links_review_ definition_review_ layout_filter_
cargo clippy --locked -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
