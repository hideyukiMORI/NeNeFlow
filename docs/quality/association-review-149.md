# #149　未対応の関連線がある図の部分閲覧

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/149)・[ADR 0076](../adr/0076-association-review.md)

ED-035、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査・結果

- [25例の調査](lane-declaration-order-148.md) で InvalidEdge だった31・36・37番には association、37番には dataInputAssociation と dataOutputAssociation の BPMNEdge もあった。flow_storage の Element・ReferenceIndex・Edge で宣言先を区別し、折れ点検査を経て未対応の図形として数える。未定義や異種の参照、重複、折れ点の破損は引き続き拒否。関連線自体の意味・端点を解釈したり工程間の経路に変換したりしない。スキーマ変更なし。
- D の set.rs と実ライブラリで該当3件のみ再検査。31番は ReadOnly(Diagram) 5工程3経路、36番は同6工程0経路、37番は ReadOnly(Extension) 4工程2経路。全件で書出し拒否と原本バイト不変。#148 の結果と合わせて25件中10件編集、12件閲覧、3件診断。残る診断は多段サブプロセスと複数内部プロセス。これは選定試料での内訳で、標準全体の適合率を示さない。
- flow_view で図形・参照は対応部分のみ表示する旨を12言語で明示。母語話者による確認は未実施。Windows UI Automation で非表示の専用プロセスに31番を開き、DPI 120 で「読取専用　図形や参照は対応部分のみ表示します」を取得。保存・別名保存・削除・手作業タスクの無効、原本ハッシュ不変、終了コード0を確認。
- 低優先度、オフライン、1ジョブ、試験1スレッド。cargo fmt -p flow_storage -p flow_view;cargo clippy --locked -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py、規約負例32件、cargo test --locked -p flow_storage -p flow_view --lib -- association_review unsupported_input bad_references missing_and_invalid_diagrams route_summary edge_refs read_only every_language v1_fixture で保存10件・画面5件、cargo build --locked -p flow_app --bin flow_app 成功。単体試験のデータ関連は ID と図形の参照判定専用で、データ入出力の完全なモデルではない。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/149-associations に保持し、統合・必要反映後に整理する。
