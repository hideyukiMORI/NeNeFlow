# 参照の状態名を画面と印刷で表示

2026-12-23 JST　[#374](https://github.com/hideyukiMORI/NeNeFlow/issues/374) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0172](../adr/0172-data-state-label.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-119・120、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。適用例外なし。[PR #373](https://github.com/hideyukiMORI/NeNeFlow/pull/373) の d6ce23f から開始。前件は手元588件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51229861591) 成功。#372 終了、main 同期確認後に試験用 exe と pdb を整理した。

## 仕様との照合

[OMG BPMN 2.0.2 §10.4.1](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=234) の定義名と参照の状態名の表記を確認。flow_domain は定義の位置と集合判定に一つの索引を使用する。flow_view の共通投影で表示文字列を組み立て、画面と印刷の既存の描画に渡す。XML・DI、依存やスキーマの変更なし。

Claude の design プラグインを指定し、架空例を使い /design と design:design-critique で相談。Canvas による視覚共有は利用できず、後者の文章での助言を参照した。名称がないときは状態のみ、非表示の状態 ID を名称に代用しない。別名優先案については規格を優先し、オブジェクト定義名がない場合に参照名を使う。ストア参照は自身の名称を使う。

## 検証と試行

- 保存5件、表示3件、Clippy と規約検査（負例32件）に合格。前方参照、共有する集合、異なる状態、空と名前なし、特殊文字のエスケープ、明示ラベルの中心を照合した。
- D:/NeNeFlow/outputs/374-data-state-label/ に相談結果、preview.rs、画面、印刷用 HTML を記録。#238 の画面外描画用 main を今回のユーザータスク向けに変更し、現在の flow_view と既存の frame_device でウィンドウを開かず描画。#372 の改名後の out-named.bpmn と out-empty.bpmn を再読込した。
- 1180×720 は両ラベル、960×640 の表示倍率150%は空状態とストア状態を確認。760×600 の全体表示82%で左端の「申請書」の先頭が切れたため、名前付き状態がある図では見出し用の余白を確保。倍率計算を独立させて Clippy の関数行数超過（68行）を解消。左右両端の回帰とグリッドの3件、Clippy と規約検査に合格。
- final-full、final-compact、final-scaled の PNG を目視。各図の全体表示は148%、67%、102%。左右の名称・状態が収まった。HTML 3件で参照名と角括弧、特殊文字、定義の状態「草案」の混入なし、改名と点線2本の折れ点を照合。画面の折返しと印刷の折返しはフォントと枠に依存する。極端な長文や狭い枠では省略があり得る。実際のプリンターでの出力、対話操作、状態の作図・編集は未確認または未対応。手元の必須検査と統合は #374 の PR を参照。

```powershell
cargo fmt -p flow_domain -p flow_view
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- data_state_ data_collection_ label_bounds_preview_
cargo clippy --locked -p flow_domain -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app --message-format=json
cargo fmt -p flow_view
cargo test --locked -p flow_view --lib -- data_state_labels_fit viewport::
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
```
