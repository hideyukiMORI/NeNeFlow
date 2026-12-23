# タスク内プロパティの状態を保持して比較する

2026-12-23 JST　[#370](https://github.com/hideyukiMORI/NeNeFlow/issues/370) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0170](../adr/0170-property-state.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-113〜118、ARC-001・002・008・010、RS-002・007・012、QLT-001・012・013、GIT-001〜004。適用例外なし。基点は [PR #369](https://github.com/hideyukiMORI/NeNeFlow/pull/369) の 6fd0406。前件は手元582件と [CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51209703301) 成功、#368 終了と main 一致を確認し、一時 exe と pdb を整理。

## 検証

- Semantic.xsd の tProperty と tDataState を照合。flow_domain で各プロパティに状態を保持し、状態の ID を予約。flow_storage は入出力項目と同じ状態の読込と出力を使用する。flow_review の既存の照合でタスクと項目の ID が一致した場合だけ名称と状態を比較し、flow_view では同じタスクの変更と連番にした。依存とスキーマの変更なし。
- 保存25件、表示1件合格。Clippy が見出しの関数61行を検出。配置の見出しを分けて、保存25件・表示2件、Clippy、規約検査（負例32件）が成功。項目順の入替は0件。状態と受渡先を変えると各1件。タスク名、配置、入出力仕様、プロパティ名の変更は1〜4、次のタスクは5。配置除外時は1〜3と4。
- 不正な子や本文を持つプロパティを比較対象から除き、状態の消失と誤って表示することを防いだ。形の異なる4例で関連2本を維持し、保存拒否と誤報0件を確認。状態の重複と ID 衝突も検査した。修正後の対象4件、Clippy と規約検査成功。
- D:/NeNeFlow/outputs/370-property-state/ の verify.rs と verify.mjs。[試料](../../crates/flow_storage/fixtures/data-links.bpmn)の property に状態を追加。named は状態 ID と日本語・特殊文字を含む名称、empty は空の状態。専用領域の応答待ちが長く、ディスク待ちとコンパイル・リンクの進行を照合し、重複起動せず完了を待った。
- 2例とも原本の置換拒否と不変、移動・削除拒否、改名と取消・再実行、差分1件、別名保存、再読込と編集再開、印刷用 HTML の点線矢印2本と折れ点を確認。bpmn-moddle で関連からプロパティと状態までの参照を照合し、警告0件、再保存後のプロパティ一致、差分0件。XSD 6件成功。
- 片側だけのプロパティ追加・削除、プロセス直下の項目、データ参照の状態、型、作図と実紙印刷は未対応または未確認。最終コミット、必須検査とマージ先は #370 の PR を参照。

```powershell
cargo fmt -p flow_domain -p flow_review -p flow_view -p flow_storage
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- task_io_ data_links_ property_state_
cargo clippy --locked -p flow_domain -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_view --lib --no-fail-fast -- task_io_ data_links_ property_state_ layout_filter_
cargo test --locked -p flow_storage --lib -- property_state_ data_links_reject_extra_properties_and_settings
cargo build --locked -p flow_app --bin flow_app --message-format=json
```
