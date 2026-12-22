# 外部 BPMN を業務の改訂に使えるか　#198

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/198)　ED-006、OP-001〜005、FR-003〜007、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 取込後にできたこと

| 試料 | 台帳・差分の実測 |
| --- | --- |
| [購買申請](../../crates/flow_storage/fixtures/approval-old.bpmn) | 初版を登録。部長承認の下限を100万円から50万円へ変更し工程を右に40移動。条件1件・配置2件を検出 |
| [MIWG A.1.0、A.2.0、A.3.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) | それぞれ初版を登録。タスク1件の改名に対して各1件の名称変更を検出 |
| 同 B.2.0、[bpmn-js copy-properties](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) | 図要素・拡張の制限で閲覧専用。登録を拒否。台帳・原本のバイト列は不変 |

- 先頭4業務で旧版と下書きを再読込後に照合。初版の担当と手順書への参照、確認日・次回期限を設定し、改訂理由を記録して第2版を確定。確認済みの扱いは引き継がず、第1版の確認履歴を保持。期限は継続。担当と手順書は引継ぎ待ちから明示的に移した。第1版を復元しても第2版は現行版のまま、履歴2件、下書きは第1版に一致。バックアップを別フォルダに復元して台帳の内容とバイト列を照合。手順書本体はバックアップ対象外で、テストでは参照先を移動していない。
- 実装の境界は DocumentFile::open → Ledger::register / save_draft / publish / change_guide / restore / backup / recover。比較は同一由来を確認した対で review_flows を呼んだ。購買の改訂案は [変更後の試料](../../crates/flow_storage/fixtures/approval-new.bpmn) をテストから直接 save_draft に渡した。利用者の画面で任意の別ファイルをそのまま下書きに差し替える操作や、実際の利用者による操作性は未検証。再読込は Ledger::open で、OS の再起動は行っていない。
- 追加調査で [高さの異なるレーンの例](../../crates/flow_storage/fixtures/uneven-lanes.bpmn) の承認工程のレーン名だけを審査から経理に変更。双方 Import、lane_of は異なる名前を返したが、配置を除く変更表は0件、未対応も0件。比較の課題として分離。 この件数は review_flows の直接呼出し。[#199 での修正とアプリ経由の結果](lane-review-199.md)。

## 再現と記録

cargo fmt -p flow_storage → cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo test --locked -p flow_storage --lib -- external_ledger_preserves_originals_and_revision_boundaries。違反例32件と追加テスト1件成功。既存の試験用フォルダ規約に合わせて target 配下の専用フォルダに一時台帳を作成し終了時に整理する。回帰試験は初版・下書き・理由・担当・期限・確認・復元、原本と閲覧専用図の拒否を検証する。製品コード・保存形式・依存は変更なし。

低優先度、1ジョブ、1スレッド、オフライン。cargo build --locked -p flow_app --bin flow_app のライブラリを使い、D:/NeNeFlow/outputs/198-external-ledger/pass1/ledger.rs を rustc --edition=2024 でビルド。上表の6入力を順に試し、結果は report.txt。レーンは同出力領域の lane1/compare.rs と report.txt。検索時の未存在パスと PowerShell のワイルドカード不一致は実ファイル名で確認し直した。全体ゲート・PR・統合・公開は未実施。追加 worktree なし。未統合の試験資料は統合・必要反映後に整理する。
