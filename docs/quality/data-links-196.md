# #196　外部図のタスクとデータ参照を結ぶ入出力関連線を復元する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/196)・[ADR 0123](../adr/0123-data-links.md)

ED-082、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[bpmn-js copy-properties](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) でタスクに入る2本と出る2本、[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) で後置されたデータ参照からの入力1本を表示。後者は (395,284) → (442,284) → (442,188) の経路。未対応図要素6→5。96ノード・経路87、未対応モデル15のまま。両図とも閲覧専用。

- [OMG BPMN 2.0.2 図8.11と Data Association](https://www.omg.org/spec/BPMN/2.0.2/PDF) を調査。flow_domain の Process に DataLink を分離し、flow_storage の ReferenceIndex でタスク直下の property・ioSpecification と入出力、文書内のプロセス順、DI 端点を解決。出力は明示ソースと省略の双方を扱う。flow_view の編集画面と全体表示は展開中のタスクに限って点線と終端矢印を表示。経路件数・編集・比較の意味は広げない。変換、代入、複数ソースは未対応のまま。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回は finish 61行のため接続先検査をノード解決に移動。読み取り専用の入力も inspect で扱う。最初の実測で B.2.0 の未対応モデルが13になり、レーン集計後に閲覧専用化して15に復元。再ビルド後に D の corpus.rs で外部2例と fixtures/data-links.bpmn の表示件数、入力不変、write_bpmn・編集再開拒否を確認。report.txt と report2.txt に記録。自作図は .NET XmlSchemaSet + BPMN20.xsd で検証成功。
- テスト追加時の Clippy 複雑度13は経路の照合を分離して修正。fmt・Clippy・規約検査後に cargo test --locked -p flow_domain -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- data_links_ association_review data_references data_store_refs collaboration_review boundary_event review_only subprocess_。41件と違反例32件成功。別の工程・プロセス、不明な参照、DI 不整合、複数ソース、代入、変換、重複・不正な経路も確認。低優先度、オフライン、1ジョブ、1スレッド。
- D の実描画ハーネスで印刷プレビュー拒否を検査してから自作図1280×720と680×420、公開図1140×750と1440×960を出力。応答中断で実行セルを再取得できず、出力4枚と検査コードを直接確認。再実行なし。サンドボックスの git status は所有者違いのため所有ユーザーで確認。PowerShell で候補名・ワイルドカードによる探索失敗は既存フォルダを明示して再確認。自作図は経路0、関連線2。公開図は注釈と内部タスクの線1本が残課題。B.2.0 は縮小時の文字重なりも残る。

![自作図の入出力](../design/DataLinks-196.png)

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/196-data-links に保持し、統合・必要反映後に整理する。
