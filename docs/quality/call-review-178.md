# #178　呼出アクティビティの閲覧

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/178)・[ADR 0105](../adr/0105-call-review.md)

ED-064、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 対応と制約

[OMG BPMN 2.0.2 §10.3.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=212) を確認。flow_domain の CallKind と FlowNode に呼出先 ID と種類を保持。flow_storage は宣言と QName を同じ XML 境界で解決。折りたたまれた呼出先だけ全体の図示を省略できる。通常の配置不足・中途半端な内訳・不正な接続先は拒否。flow_edit の採番と編集保存は対象外。flow_review は単一プロセスで呼出先変更を要確認にする。flow_view は太枠・折りたたみ記号・ユーザータスク記号と12言語の名称に対応。未配置の内訳はモデルに残し、閲覧画面からは除外。外部参照をたどらない。読取専用図の印刷は既存の制限を維持。

## 試験

- #176 は [MIWG B.1.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.1.0.bpmn) が InvalidSource、[B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) は InvalidTarget。今回は D の set.rs でともに ReadOnly(Diagram)。前者は31要素28線のうち28要素26線を表示、後者は96要素87線のうち93要素85線。3件ずつの呼出先 ID と種別、折りたたみ状態を確認。ともに未配置の内訳は3工程2線。各2プール、通信2線。レーン、データ関連、イベント定義、反復等に未対応部分があり完全再現ではない。
- 自作 calls.bpmn は6要素3線のうち4要素2線が表示対象。3図とも原本不変・保存と EditSession::resume の拒否・XSD 合格。D の first で公開図1740×980、自作図1280×720と680×420を出力。[自作図の選択画面](../design/Calls-178.png)で太枠3件、人物、＋と種類名、B.1.0 で展開枠と内訳を確認。B.1.0 の一部の英単語の折り返しと枠線にかかるラベルは改善の余地あり。Claude /design は #175 で週間上限を確認済み。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py、cargo build --locked -p flow_app --bin flow_app 成功。cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- call_activity collaboration_review participant_ subprocess_ subplane boundary_event every_language external_inspection invalid_ids_and_process_scope missing_diagram で編集5、比較5、保存26、表示10の46件と違反例32件合格。テスト追加時に呼出先の比較理由を明記し、FlowNode の未命名タスクの説明を正しい位置に戻した。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/178-calls に保持し、統合・必要反映後に整理する。
