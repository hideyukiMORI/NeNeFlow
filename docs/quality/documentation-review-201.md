# #201　説明文だけが変わる改訂を見つける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/201)・[ADR 0127](../adr/0127-documentation-review.md)　FR-001〜009、ED-006 / 023、OP-001〜002、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[購買図](../../crates/flow_storage/fixtures/documented-purchase.bpmn)の説明文だけを変えた。旧版と新版はいずれも Import。#200 の変更表は0件。今回の変更で3件。外部2ファイルと、台帳に保存して開き直した現行版・下書きの比較で、配置を除いた変更表の全文が一致した。原本バイト列は不変。式は未評価のまま。

| 場所 | 順番 | 旧版の該当箇所 | 新版の該当箇所 |
| --- | --- | --- | --- |
| プロセス purchase | 1 | 承認後に発注 | 承認後に通知 |
| 経路 route | 1 | 決裁基準は税込 | 決裁基準は税抜 |
| 工程 submit | 2 | 添付資料を確認 | 領収書も確認 |

![変更表と図上の番号](../design/DocumentationReview-201.png)

flow_review が保持済みの documentation を比較し、変更された記載位置だけを旧・新で出す。途中に挿入すると後続の位置も変わる。変更なしの先頭の説明文は出さない。ID・本文・明示した text/plain を対象とし、同じ文字になる CDATA と実体参照の違いは出さない。型や親が異なる工程、親や種別の異なる経路の説明を対応付けない。flow_view の番号は工程・経路の他の差と連続させる。プロセスには図上の番号を置かない。文書全体の一致、説明の妥当性、承認、外部資料は判定しない。保存形式は不変。

## 試験記録

- cargo fmt -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。見出し変更後の Clippy で fmt が62行と判明。比較範囲の出力を scope に分離し、再検査成功。違反例32件成功。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_app --lib --no-fail-fast -- documentation_ purchase_files japanese_report layout_filter stable_order change_kinds uncertain_identity cancelled_comparison section_navigation report_limit hide_layout_preserves approval_pair_has。アプリ3、比較5、保存9、表示3の計20件成功。空と欠落、説明の入替、空白・改行、ID、異種工程、配置を隠した番号を含む。
- cargo build --locked -p flow_app --bin flow_app 後、D:/NeNeFlow/outputs/ 以下の 200-parent-review/notes、201-documentation-review/notes と notes2 の compare.rs を各変更段階で rustc --edition=2024 で実行。ReviewWorker まで照合。Direct2D で1280×720と680×420を描画。初回は見出しが全て「説明文」。対象を見出しに追加し、比較範囲も訂正して再描画。図上の2・3番と変更表、狭い画面の先頭の旧新版を確認。手動の画面操作は未実施。
- Cargo は低優先度、オフライン、1ジョブ、テスト1スレッド。追加作業コピーなし。検証用の D 出力は統合前のため保持。全体ゲート、PR、統合、公開は未実施。
