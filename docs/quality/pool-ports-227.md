# #227　依頼と回答の接点を分離

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/227)・[ADR 0152](../adr/0152-pool-ports.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-012 / 099 / 100、ARC-001 / 002、QLT-012 / 013、GIT-001〜004。適用例外なし。

- #226 の見積依頼で、取引先側の終点と始点が (256,88) で重なった。flow_domain の routing で接続相手の中心または隣の折れ点をプールの辺に投影し、角から12の余白を確保。辺長24以下では中央。その他の図形と関連線は従来の接点。
- flow_domain、flow_edit のテストで上下左右、短い辺、角の制限、作図プレビューと確定、移動・折れ点・取消・再実行を確認。低優先度・1ジョブで関連55件と規約検査の負例32件が成功。
- D:/NeNeFlow/outputs/227-pool-ports/ で #226 の作図操作を再現。minimum.png で縦線2本を確認。印刷用 HTML は path で検索した後、polyline で x=158 と356、両方に丸・開いた矢印を照合。verify.mjs と verify.rs で bpmn-moddle 復元、差分0、改名後1件、BPMN20.xsd 検証3件成功。
- compare.rs はテストビルド後の依存ライブラリ参照に失敗したため、アプリを再ビルドして解決。旧図を開いて出力し元バイトと一致。外部再保存した旧図の工程名を変えても旧接点を維持。作図結果の新旧差は配置2件、業務0件。相手が同位置の場合や端に集中する線の全分離、実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_domain -p flow_edit
cargo clippy --locked -p flow_domain -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_domain -p flow_edit -p flow_storage -p flow_view --lib --no-fail-fast -- pool_ _pool message_ bend_ reconnect_ self_loop connection_ routing_ route_ move_
cargo build --locked -p flow_app --bin flow_app
```
