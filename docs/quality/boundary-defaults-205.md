# #205　外部再保存で境界イベントの指定が省略された場合

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/205)・[ADR 0131](../adr/0131-boundary-defaults.md)　FR-003〜007 / 013、ED-060 / 062、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## きっかけ

#203 の復元試験の外部試料33件は別名保存可18、読取専用15。原本は全件不変。18件は保存後、15件は書出し拒否後に再読込し、同じ図同士の比較で全件0件。続いて別名保存ができた18件を bpmn-moddle 10.0.0 で読み、無変更の再保存版とプロセス名を追加した版を用意した。以下はこの試料だけでの結果。外部ツールの画面・実行エンジンや BPMN 全体の適合性は評価していない。

| 検査 | 結果 |
| --- | --- |
| 外部で読込、再保存、改名後の再読込 | 18件すべて警告なし。工程 ID・型・名称・両端、プロセス ID と名称の読戻しを照合 |
| 2種類の外部版を Flow で再取込 | 18組すべて Import。外部版同士の差は改名1件ずつ。改名後も別名保存と再読込に成功 |
| Flow から外部を経由し、無変更の再保存版と比較 | #204 時点で内部モデル一致15件。MIWG A.1.0、A.2.0、A.3.0 は既定値の省略、数値表記などが異なり完全一致しない。変更表が0件だったのは17件 |
| 問題が出た [MIWG A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/A.3.0.bpmn) | #204 で確認待ち2件、#205 の同一入力では両方向で0件。Flow 保存版と外部改名版を直接比較しても改名1件だけ。モデルの厳密な不一致は維持 |

## 判定

外部経由でメッセージ境界の parallelMultiple="false"、エスカレーション境界の cancelActivity="true" と parallelMultiple="false" が省略された。元のメッセージ境界の cancelActivity="false" は維持された。OMG の XSD 単独 URL は検索ツールで取得できず、[BPMN 2.0.2 のスキーマ表](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=311) と取得済み Semantic.xsd（116、196行）で既定値を確認した。

flow_domain の Attachment が実効値を返し、FlowNode::same_attachment が取付先と両フラグを照合。flow_review は変更と根拠の両方に同じ判定を使用。割り込みなしの表示と並列指定の編集保護も同じ実効値を使う。明示・省略を区別する保存形式と等価判定を変更しない。他の拡張・属性の差を無視する一般規則は設けない。

## 実行記録

- D:/NeNeFlow/outputs/ の 203-collaboration-comparison/roundtrip に試料と check.rs、204-process-names/interop に node interop.mjs、readback.rs、結果。A 系の XML は Compare-Object で調査。205-boundary-defaults/miwg の readback.rs で該当例のみ再検査。Rust の検証用プログラムは rustc --edition=2024 で開発版にリンクした。外部入力の変更なし。
- cargo fmt -p flow_review -p flow_storage -p flow_domain -p flow_view → cargo clippy --locked -p flow_review -p flow_storage -p flow_domain -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_review -p flow_domain -p flow_view -p flow_storage --lib --no-fail-fast -- boundary_ error_event_ attachment_ non_interrupting timer_ collaboration_comparison → cargo build --locked -p flow_app --bin flow_app。低優先度、オフライン、1ジョブ、1スレッド。規約違反例32件、比較3・保存22・表示8の計33件成功。flow_domain 直下のフィルター該当は0件で、取付先と有無は比較テストから検証。
- [自作の期限・連絡の図](../../crates/flow_storage/fixtures/boundary.bpmn)で明示・省略、1 と 0、属性の保存、割込と並列指定の実際の変更、タイマー式 P1D → P2D の変更に既定値の表記差が混ざっても取付先の変更としないことを確認。追加作業コピーなし。D の試験記録は統合前のため保持。全体ゲート・PR・統合・公開は未実施。
