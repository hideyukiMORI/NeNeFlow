# #148　レーン宣言順と上下順の分離

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/148)・[ADR 0075](../adr/0075-lane-declaration-order.md)

ED-034、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 取込調査

bpmn-js の BPMNLabel を含む検索結果から、ラベル・レーン・サブプロセス・共同作業などの境界を含む25例を抽出。無作為標本や適合率の測定ではない。リンクの commit で固定し、XML の内容は D:/NeNeFlow/outputs/147-boolean/set にのみ保存した。実ライブラリを使う set.rs で DocumentFile::open、編集可なら write_bpmn → read_bpmn でモデル一致、閲覧専用なら書出し拒否、全入力のバイト不変を確認。Import は別名保存できる取込、ReadOnly は保護、他は読込時の診断。

| 番号 | 公開例 | #147 | #148 での再確認 |
| --- | --- | --- | --- |
| 4 | [TextRenderer.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/draw/TextRenderer.bpmn) | Import | 対象外 |
| 5 | [Modeler.copy-paste.b.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/Modeler.copy-paste.b.bpmn) | ReadOnly(Attribute) | 対象外 |
| 6 | [Modeler.copy-paste.a.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/Modeler.copy-paste.a.bpmn) | ReadOnly(Attribute) | 対象外 |
| 7 | [lane-flowNodes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/lane-flowNodes.bpmn) | Import | 同じ |
| 10 | [BpmnRenderer.labels.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/draw/BpmnRenderer.labels.bpmn) | Import | 対象外 |
| 12 | [basic.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) | OutsideProcess | 同じ |
| 15 | [SetColor.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/SetColor.bpmn) | ReadOnly(Diagram) | 対象外 |
| 18 | [sequenceFlow-ordering.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/import/sequenceFlow-ordering.bpmn) | ReadOnly(Diagram) | 同じ |
| 19 | [UpdateLabel.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/UpdateLabel.bpmn) | ReadOnly(Diagram) | 対象外 |
| 21 | [BpmnUpdater.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/BpmnUpdater.bpmn) | Import | 対象外 |
| 22 | [LabelLink.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/label-link/LabelLink.bpmn) | Import | 対象外 |
| 24 | [properties.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/properties.bpmn) | ReadOnly(Diagram) | 対象外 |
| 25 | [BpmnRules.insert.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.insert.bpmn) | Import | 対象外 |
| 29 | [BpmnRules.process.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.process.bpmn) | ReadOnly(Diagram) | 対象外 |
| 31 | [BpmnRenderer.simple-cropping.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/draw/BpmnRenderer.simple-cropping.bpmn) | InvalidEdge | 対象外 |
| 32 | [collaboration.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/collaboration.bpmn) | ReadOnly(Structure) | Import |
| 33 | [lanes.only.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes.only.bpmn) | ReadOnly(Attribute) | 同じ |
| 36 | [bpmn-search-sorting.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/search/bpmn-search-sorting.bpmn) | InvalidEdge | 対象外 |
| 37 | [copy-properties.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/copy-properties.bpmn) | InvalidEdge | 対象外 |
| 38 | [BpmnRules.messageFlow.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/rules/BpmnRules.messageFlow.bpmn) | ProcessCount | 対象外 |
| 39 | [AutoResize.lanes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/auto-resize/AutoResize.lanes.bpmn) | ReadOnly(Diagram) | 同じ |
| 40 | [LabelLayouting.move.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/LabelLayouting.move.bpmn) | Import | 対象外 |
| 54 | [lanes-flow-nodes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/lanes/lanes-flow-nodes.bpmn) | ProcessCount | 同じ |
| 55 | [LabelBoundsSpec.simple.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/LabelBoundsSpec.simple.bpmn) | Import | 対象外 |
| 56 | [LabelLayouting.initial.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/LabelLayouting.initial.bpmn) | Import | 対象外 |

#147 は9件取込、10件閲覧、6件診断。#148 は laneSet のある7件だけ再検査、32番の1件が閲覧から取込に変わった。他の結果と合わせて10件取込、9件閲覧、6件診断。既存の取込9件の保存出力は check.mjs と XSD で各件を検査し警告・エラーなし。診断のうち31・36・37番で InvalidEdge が出るため次に対象の線を調べる。

## 変更と検証

- flow_domain の Process とレーン編集で宣言位置に対する画面上の行を記録。従来の位置・所属検査を上から順に適用し、flow_storage の Output は宣言順で書き出す。上下操作は2行の内容を交換し、削除で対応を詰め、追加は末尾へ。スキーマ変更なし。
- 低優先度、オフライン、1ジョブ・試験1スレッド。cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view;cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings;python -B eng/conformance.py、規約負例32件、cargo test --locked -p flow_edit -p flow_storage --lib -- lane_ participant_edit_lane v1_fixture edge_refs_follow で編集4・保存16件、cargo build --locked -p flow_app --bin flow_app が成功。自作の異高レーンを逆順にし、上下入替・復帰・各位置の削除・追加・再読込を確認。
- reverse.rs・reverse.mjs で32番を Import → 別名保存 → Native → bpmn-moddle 10 読込・再保存・再読込（警告なし、23 ID・平面9要素）→ Import。宣言 Lane_2 → Lane_1、上から Lane_1（y=86、高さ120）→ Lane_2（y=206、高さ125）、上段の3件の参照順を確認。原本ハッシュ不変、モデル一致。XSD は3段階とも成功。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/148-lane-order に保持し、統合・必要反映後に整理する。
