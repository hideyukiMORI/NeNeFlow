# #203　同じ協調図の改訂を比較する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/203)・[ADR 0129](../adr/0129-collaboration-comparison.md)　FR-001〜011、ED-062 / 070 / 083、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 公開図の本文だけを変えた試験

既存の外部試料33件から注釈を含む8件を抽出。それぞれの原本と本文を変えたコピーの組で検証。異なる作成元のファイルを同一由来とみなしていない。公開図の XML と画像はリポジトリに収載していない。

| 試料 | 与えた改訂 | 配置を除く検出結果 |
| --- | --- | --- |
| #147 の case12、19、29、31 | 注釈を各1件変更 | 各1件。19・31は Import、12・29は ReadOnly |
| case36 | 2つの空の注釈に追記 | 2件、ReadOnly |
| [case37](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) | 説明文と注釈を各1件変更 | 2件、ReadOnly |
| [MIWG B.1.0 と B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/tree/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference) | 各図の注釈を「取扱変更」に変更 | #202 では MissingProcessId。#203 では各1件、各4プロセス。保存は拒否 |

- D:/NeNeFlow/outputs/ の 147-boolean/set と 169-miwg が原本。202-annotation-review/public の cases.rs で前6件を確認し、後2件が拒否されることを発見。203-collaboration-comparison/public の最初の試験は B.1.0 の ISO-8859-1 宣言の下に UTF-8 を直接挿入したため文字化けし、本文の検査で停止。public2 で原本が ASCII 範囲であることを確認し、XML の数値文字参照で追記。両図で日本語の本文と差分数、保存拒否、原本不変を確認。B.1.0 は未対応モデル31・図形10、B.2.0 は26・9が残る。全体の一致や編集可否はこの比較から判断できない。

## 判定の範囲

flow_storage が XML 読込時に検証した所属を flow_domain の CollaborationScope に残す。flow_review は同一由来の確認後に協調図 ID と全プロセス ID の集合を照合する。共通 ID の所属が異なる場合、または一方だけが複数プロセスの場合は比較を止め、flow_app に理由を表示する。各プロセスの説明文は ID 順。要素 ID が変わった場合は対応を推定しない。保存形式、依存、原本は変更しない。

## 受付と現場の図

[自作の修理依頼](../../crates/flow_storage/fixtures/partners.bpmn)で「修理を依頼 → 点検を依頼」「現場 → 修理班」の2件を検出。ReviewWorker の結果と配置を除いた変更表が一致。BPMN 書出しと台帳登録は拒否。原本と登録を試した台帳のバイト列は変化なし。

![受付と現場の改訂](../design/CollaborationComparison-203.png)

初回は内部プールを外部と記載し、比較用の縮小図で番号と名前が重なった。内部プールと明示し、flow_view で枠の左に名前、右に番号を置く。Claude /design を非表示で呼び出したが週間上限で助言は得られなかった。Direct2D の出力で1280×720と680×420の旧・新の名称と番号を確認。極小の枠は名前を省略する。長い名前や左右に隣接するプールの見え方は未確認。

![小さい画面での表示](../design/CollaborationComparison-small-203.png)

## 実行記録

- cargo fmt -p flow_review -p flow_storage -p flow_domain -p flow_view -p flow_app → cargo clippy --locked -p flow_review -p flow_storage -p flow_domain -p flow_view -p flow_app --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。試験追加後の Clippy で複雑度15を検出して所属確認を分離。表示修正時に diagrams が63行となり、旧版・新版の見出し描画を分離。再検査で違反例32件を含め成功。
- cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_app --lib --no-fail-fast -- collaboration_ annotation_review outer_notes documentation_review purchase_files japanese_report layout_filter section_navigation report_limit hide_layout_preserves uncertain_identity identical_pair cancelled_comparison message_flow scope_ partner_。アプリ2、比較5、保存24、表示3の計34件成功。協調図の混在、別の協調図・プロセス集合、同じ ID のプール・工程・経路・注釈が別の所属になる場合、同一由来未確認の拒否を含む。各プロセスの説明文を ID 順で確認。数値文字参照の注釈も自動試験に追加。
- 表示修正後に cargo test --locked -p flow_storage -p flow_view -p flow_review --lib --no-fail-fast -- collaboration_comparison pool_badge purchase_files japanese_report layout_filter。重複を含む8件成功。上記 D 領域の 203-collaboration-comparison/office と office2 の compare.rs、公開図の cases.rs は rustc --edition=2024 で実行。低優先度・オフライン、Cargo は1ジョブ、テスト1スレッド。追加作業コピーなし。統合前の D の試験結果は保持。画面の手動操作、全体ゲート、PR、統合、公開は未実施。
