# #147　真偽値属性の数値表記

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/147)・[ADR 0074](../adr/0074-boolean-attributes.md)

ED-033、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 確認と変更

- [W3C XML Schema Part 2 §3.2.2](https://www.w3.org/TR/xmlschema-2/#boolean) と Semantic・BPMNDI・DC の XSD で型を照合。flow_storage の Qualified::attributes でモデル構築と外部照合の双方に適用する。process の2属性、タスクの補償指定、BPMNShape の3属性、Font の4属性に限定。展開状態だけの独自判定を解消。出力表記、スキーマ、依存変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。cargo fmt -p flow_storage;cargo clippy --locked -p flow_storage --no-deps --tests -- -D warnings;python -B eng/conformance.py、規約負例32件、cargo test --locked -p flow_storage --lib -- boolean_attributes label_style plane_order_protects qualified_ subprocess_ v1_fixture modeler_ の16件、cargo build --locked -p flow_app --bin flow_app が成功。書式・レーン・数量・サブプロセスの4例で true / false と等価。数値のような名前と数量は維持。実行・補償あり、縦方向、大小文字違い、二桁、非 XML 空白、別名前空間の同名属性は閲覧専用。
- styled-labels.bpmn の真偽値を 1 / 0 に変更し申請の名前を文字列 1 にした D の試料で numeric.rs・numeric.mjs を実行。Import → 別名保存 → Native → bpmn-moddle 10 読込・再保存・再読込（警告なし、18 ID・平面7要素）→ Import。原本ハッシュとモデル一致。実行不可、工程名、マーカー、太字・斜体の値を照合。既存の条件式1件の意味は評価しない。XSD は3段階とも成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/147-boolean に保持し、統合・必要反映後に整理する。
