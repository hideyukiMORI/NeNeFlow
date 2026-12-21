# #160　強制終了を識別して取り込む

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/160)・[ADR 0087](../adr/0087-terminate-event.md)

ED-046、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 実装

[OMG BPMN 2.0.2 §10.5](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=275) を参照。flow_domain は TerminateEnd に終了の接続制約を適用。flow_storage の XML 境界と出力は endEvent の直下でのみ定義を認識し、ID の省略を保持。flow_review は通常終了・メッセージ終了からの変更を要確認にする。flow_view は画面・印刷の円の比率を共有し、12言語で種類名を表示。flow_edit の新規配置は増やさない。

![通常終了と強制終了](../design/Terminate-160.png)

## 試験と制約

- GitHub の検索と [bpmn-js のイベント集](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/fixtures/bpmn/draw/events.bpmn) を確認。D の試験で単一ファイル名を PowerShell の引数展開で渡すと NotFound。直接指定に修正。原本は Flow と .NET の両方で131行目の未宣言接頭辞 bpmn を拒否。D の別コピーで当該箇所のみ既定名前空間に直すと46工程を読取専用で開いた。未対応モデル47件、保存拒否。原本を正常取込した件数に含めない。
- cargo build --locked -p flow_app --bin flow_app。fixtures/terminate.bpmn と実装をリンクした trial.rs で別名保存と再開、trial.mjs で bpmn-moddle 再出力と再取込。26 ID・図上11件。通常終了と強制終了、定義 ID、接続先、再取込モデル一致、原本ハッシュ不変。警告なし。原本・保存・外部出力で XSD 合格。
- cargo test --locked -p flow_view -p flow_storage -p flow_review -p flow_edit --lib --no-fail-fast -- terminate_end message_event intermediate_ parallel_tool_hits invalid_sources_and_targets 18件合格。ID 省略、改名、重複・誤配置・多重定義・終了からの接続の拒否、印刷、比較、ツール位置。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py 合格。初回の関数長超過は配置行とツール記号の座標を切り出し解消。違反例32件。オフライン低優先度1ジョブ、試験1スレッド。
- 実描画1280×720、680×420で通常と強制の内円と選択時の種類を確認。既存規則を使い Claude /design の上限期間の再試行は省略。コンパクト全体表示で右端の「処理を打ち切る」がパネルに隠れることを発見。保存文字列は維持。別課題で扱う。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/160-terminate に保持し、統合・必要反映後に整理する。
