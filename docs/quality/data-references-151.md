# #151　データオブジェクトとストア参照の保持

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/151)・[ADR 0078](../adr/0078-data-references.md)

ED-037、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[公開の sequenceFlow-ordering.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/sequenceFlow-ordering.bpmn) で、プロセス直下の参照が定義より先に現れ、DI には参照の図とラベルだけがある。Semantic.xsd の dataObjectRef は IDREF、dataStoreRef は QName。前者を同一プロセスの定義に限り解決し、後者は属性のないストア記号のみ扱う。

- #150 の実行物を使用した D の set.exe で、18 の複製からデータ3件と図だけを除いても ReadOnly(Attribute)。プールとレーンに isHorizontal を明記した複製は Import。#151 後の data-set.exe で原本は ReadOnly(Diagram) → ReadOnly(Attribute)、データ3件・工程6・順序2を復元。方向だけ明記したコピーは Import となり再読込一致。29 と37 は図・拡張の保護を継続。原本は変更なし。方向省略は次の課題で扱う。
- flow_domain の宣言列・平面列・ラベルと採番を拡張。コンテナの形状列は参照だけ、比較の対象外件数は定義・参照と図を分離。flow_storage は dataObject と dataObjectReference と dataStoreReference、図、名前を保持。集合 true、型、状態、外部ストア、欠落参照を編集不可にする。
- [試験図](../../crates/flow_storage/fixtures/data-shipping.bpmn) は、異なる順の宣言・図と注釈を併置。D の trial.rs、trial.mjs で DocumentFile::open → 別名作成と Native 再読込 → bpmn-moddle 読込と再出力 → Import で Process 一致、40 ID、平面18件、警告なし、原本ハッシュ不変、XSD 3段階合格。
- [Direct2D](../design/Data-151.png) と680×420の全体表示を確認。flow_view は書類と円筒の輪郭を画面と印刷で共有する。実印刷用 HTML の図形座標・名称・エスケープを検査。実紙印刷は未実施。#150 の /design 週間上限が継続している時間帯のため既存の描画規則を使用した。
- 低優先度・直列。cargo fmt と cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_review、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。初回は描画関数63行を座標定数の分離で解消。追加試験の拒否理由の借用型を合わせて storage の検査に合格。`cargo test --locked -p flow_storage -p flow_view --lib -- data_references annotation_text_and model_order_preserves plane_order label_style_shared preview_escapes no_empty_or_unpositioned` 11件成功。工程改名を挟む往復、共通定義、順序線の不正端点、未知参照、注釈、ラベル、宣言・平面順、印刷境界を検査。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/151-data に保持し、統合・必要反映後に整理する。
