# #238　データオブジェクトの集合指定を保持・表示

2026-12-22 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/238)・[ADR 0163](../adr/0163-data-collection.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-110 / 111、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- [OMG BPMN 2.0.2 表10.52・図10.53](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=235) を確認。Web の PDF 画面取得は文字情報のみ。D 上の PDF 探索で Store の旧試験用フォルダにアクセス拒否があり、再利用せず。#233 の /design 週間上限中のため外部助言なし。既存の画面・印刷の共通輪郭を使用。
- flow_domain は DataItem と Process の索引で定義と参照を関連付ける。flow_storage は真偽指定を標準化し、無効値・未対応の itemSubjectRef は読取専用。従来の true 拒否試験を無効値の拒否に更新。flow_review は定義の切替を1件と数え、省略と false は同一扱い。flow_view は書類にだけ集合記号を付ける。
- 保存関連16件成功。表示の選択条件に該当する単体試験なし。Clippy で試験の複雑度が13、上限10。XML 真偽値5通りの往復と複数の参照の試験に分割。両方成功。Clippy、規約検査（負例32件）、ビルド成功。
- D:/NeNeFlow/outputs/238-data-collection/ の verify.rs、verify.mjs で単体・集合とストア・同じ集合の参照2個を確認。原本の上書き拒否、取込、工程改名、取消・やり直し、別名保存、再読込、印刷用 HTML の集合線、bpmn-moddle 再保存後の差分0件と XSD 9件成功。画面外描画の full.png、compact.png、scaled.png で書類の3本線、ストアとの区別、2箇所の参照を確認。36%で注釈は省略あり。新規作図、外部データ型、紙への印刷、全体検査・統合・申請は未実施。

```powershell
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- data_collection_ data_review_ data_store_ data_references_ data_links_ definition_review_ data_mark_ print_data
cargo test --locked -p flow_storage --lib -- data_collection_
cargo fmt -p flow_app -p flow_view -p flow_domain -p flow_review -p flow_storage
cargo clippy --locked -p flow_edit -p flow_domain -p flow_review -p flow_view -p flow_app -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
```
