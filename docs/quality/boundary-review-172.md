# #172　境界イベントの参照と割込み表示

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/172)・[ADR 0099](../adr/0099-boundary-review.md)

ED-058、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 読み込みと表示

flow_domain で取り付け先とスコープを区別し、流入を拒否。flow_storage の参照解決とイベント定義、flow_view のキャンバス・印刷、flow_review の比較・種類名、各言語の表示名を変更。割り込まない場合は二重の破線。未対応の定義と編集保存は保護する。

## 検証

- [MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) は #169 で InvalidSource。実ビルドの set.rs で ReadOnly(Structure) 10工程8線、自作 boundary.bpmn は同7工程4線。[bpmn-js の別例](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/properties.bpmn) は3工程から5工程に増え ReadOnly(Diagram)。原本不変・直接保存拒否を確認。MIWG と自作図は XSD 合格。
- D の preview.png 1280×720 ではサブプロセスの上に非割込みメッセージ、下に割込みエスカレーション。preview-compact.png 680×420 では長い名前と Task 3・4 が重なり、内側の名称も開閉記号に近い。低倍率の配置は継続課題。読取専用図の印刷操作は対象外で、SVG は単体で確認。Claude /design は #171 で週間上限を確認済み。
- cargo fmt と cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain / flow_edit / flow_review / flow_storage / flow_view）。初回は比較名関数が74行で上限60を超えたため種類名を分離。再検査と python -B eng/conformance.py（違反例32件）、cargo build --locked -p flow_app --bin flow_app 成功。cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- boundary_event event_gateway intermediate_ timer_event message_event subprocess_visibility で編集1、比較6、保存15、表示6の計28件合格。低優先度、オフライン、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/172-boundary に保持し、統合・必要反映後に整理する。
