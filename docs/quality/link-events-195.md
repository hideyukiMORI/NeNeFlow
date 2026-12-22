# #195　同じ階層の名前付きリンクイベントを送出・受信別に往復する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/195)・[ADR 0122](../adr/0122-link-events.md)

ED-081、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) の WFP-6-2 にある送出・受信を認識。未対応モデル要素17→15。未対応図要素6、ReadOnly・編集再開と保存拒否を維持。#191・#194 の試験図は Import と保存復元・編集再開に成功。入力不変。

- [OMG BPMN 2.0.2 §10.5](https://www.omg.org/spec/BPMN/2.0.2/PDF) と Semantic.xsd を参照。flow_domain は同じプロセス・親・定義名で送出1件以上に受信1件を要求する。送出の流入と受信の流出が必要。受信側の出線はこの実装で1本に限定。削除・接続・付替え・取込時に確認する。flow_storage はイベント定義の ID・名前を表示名と分離して保持。flow_review はリンク先の定義名変更を報告、flow_view は矢印を描き分け12言語で種別を表示。source・target 子要素付きや対応の不明な定義は編集対象外。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回は比較の node_name の複雑度11、イベント詳細を分離して成功。テスト追加後に fmt・Clippy・規約検査、cargo test --locked -p flow_domain -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- link_event intermediate_ conditional_event signal_event event_gateway receive_task subprocess_ every_language。48件と違反例32件成功。複数送出、重複受信・階層違い・方向違い・孤立の保護、表示名の改名、比較・印刷を確認。低優先度・オフライン・1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/link-events.bpmn)は表示名「次へ」「再開」とリンク名「受付 & 続き」を区別。DocumentFile の Import（6工程4経路）→別名保存→Native、編集再開。bpmn-moddle で26 ID・10図形と線、定義名と表示名、種別を照合。警告なし、再出力後も Import・モデル一致。3ファイル XSD 合格。[109%の実画面](../design/Links-195.png)と40%で矢印の向きと塗り分け、間に線がないことを確認。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/195-links に保持し、統合・必要反映後に整理する。
