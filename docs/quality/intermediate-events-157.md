# #157　中間イベントの受信・送出を取り込む

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/157)・[ADR 0084](../adr/0084-intermediate-events.md)

ED-043、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更と範囲

flow_domain の IntermediateEvent と FlowNode が受信・送出および定義の ID を保持。flow_storage の XML 境界と出力で単一定義を往復し、接続・注記・ラベルは既存の工程に従う。flow_edit は定義 ID を予約し新規配置は拒否。flow_review は同一 ID の方向変更を要確認にする。flow_view の画面・選択・比較・印刷と12言語の種類名を更新。受信は封筒の輪郭、送出は塗りつぶし。定義なしの送出は二重円。未対応の定義では詳細な記号を再現できず、保存を保護する。

![受信から通知までの実描画](../design/Events-157.png)

## 試験記録

- GitHub で bpmn-js の実例を検索し、メッセージ・終了イベントと図の宣言を調査。[イベント混在例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/draw/BpmnRenderer.no-event-icons.bpmn) は中間受信を含む5工程・3線を表示用に復元。タイマー・境界・エラーは残るため読取専用。[データ関連例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/elements/AssociationSpec.events.bpmn) は2工程で読取専用。[ラベル例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/behavior/LabelBehavior.bpmn) は7工程・1線・補足7件、参照付きで読取専用。#148 の29も12工程・1線で読取専用、12は多段のため OutsideProcess のまま。D の set.rs で開く処理と保存拒否、原本のバイト一致を確認。
- cargo build --locked -p flow_app --bin flow_app、実装をリンクした trial.rs で fixtures/intermediate.bpmn の別名保存と再開。bpmn-moddle で26 ID・図上11要素、受信の定義 ID と送出の匿名定義、順序フローの参照を確認。再出力後も警告なし、再取込後モデル一致。XML Schema 検証は原本・Flow 保存・外部再出力の3件合格。Direct2D の1280×720と680×420で選択、名称、方向を確認。縮小時は封筒が小さい。印刷プレビューのSVGでも確認。以前の Claude /design 利用上限が続く時間帯のため既存の描画規則に合わせた。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib -- intermediate_ subprocess_protects_other event_label_clears label_bounds_preview manual_task_ unsupported_external_details reloaded_ids_survive を対象ごとに実行。比較用の試験にプロセス ID がなく失敗し、同じ ID を設定して修正。Clippy の行数超過は図形とラベル判定の分離で解消。試験の複雑度超過は ID の一致判定を変えても解消せず、接続と改名を別の検査に分離。最終14件合格（編集2、比較1、保存7、画面4）。変更箇所のみ再実行。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格、違反例32件。オフライン、低優先度、ビルド1ジョブ、試験1スレッド。パス調査時の存在しないファイル名・ワイルドカードは一覧とディレクトリ検索で補正。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/157-events に保持し、統合・必要反映後に整理する。
