# #131　外部図のラベル書式とタスクのラベル位置

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/131)・[ADR 0058](../adr/0058-label-styles.md)

ED-017、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 調査・変更

- bpmn-js starter で参加者・工程・経路がラベル書式を参照することを確認。BPMNDI / DC のスキーマと照合。まず工程・経路を対象にした。参加者、無名レーン等を含む公開例全体は後続。
- LabelStyle を Process に保持し、明示 false、書式サイズの表記と省略、参照元削除後の定義を維持。読込時の ID 登録と再開時の採番を統一。タスクの名前は二重に描かない。未知属性は従来の照合で保護。XML スキーマ変更なし。
- 自作の styled-labels.bpmn でタスクと1経路を同じ書式に接続。生成時の余分な参照を試験前に修正。Windows の rg のパス展開失敗はディレクトリ指定で回避。

## 検証

低優先度、オフライン、ビルド・試験各1並列。

- `cargo test --locked -p flow_edit -p flow_storage --lib -- label_style label_bounds plane_order v1_fixture document_attributes_reserve unsupported_external_details` 10件成功。移動・共有元の削除、未定義、衝突、不正サイズ、未知属性、旧版のバイト一致を含む。追加の `cargo test --locked -p flow_edit --lib -- label_style` 1件成功。採番と Undo を検証。
- `cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py` 成功。試験追加後の Clippy で複雑度 11/10 を検出。書式の確認を独立させ、該当試験1件、変更2クレートの Clippy と規約検査（負例32）に合格。
- `cargo build --locked -p flow_app --bin flow_app` 成功。D の trial.rs で DocumentFile を通し Import → 別名保存 → Native → Node 権限制限下で trial.mjs（bpmn-moddle 10）→ Import。18 ID、図形と経路7件、書体、サイズ、太字、同一書式参照を確認。外部の読込2回とも警告なし、再読込モデル一致、原本ハッシュ不変。5 XSD による原本・保存後・外部再出力の検証成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/131-styles に保持し、統合・必要反映後に整理する。
