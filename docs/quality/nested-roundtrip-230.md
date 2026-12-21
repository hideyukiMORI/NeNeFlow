# #230　多段のサブプロセスと内部注釈

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/230)・[ADR 0155](../adr/0155-nested-roundtrip.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-103、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_domain の親検証とモデル順をスタックで処理。flow_storage は各層の工程を記述した後で同じ層の注釈・関連線を記述。越境・未知の親・複数平面との組合せを保護する。flow_edit と flow_view は工程を含む協調図と同じ名称限定判定を使う。開閉・削除・接続等を無効化。
- 対象55件中、従来空の子プロセスも保護していた試験1件が失敗。通常の子は親と種類を保って復元し、起動が欠けた子は保護する試験に分離。画面操作の制約試験も追加。変更した検査と周辺9件成功。Clippy・規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/230-nested-roundtrip/ で verify.rs、verify.mjs を実行。#147 の Camunda Modeler case12 は原本が Structure（非対応1）、空 laneSet だけを除いたコピーは EditRules（非対応0、InvalidTarget）で停止。内部の境界イベント2件と該当図形も除いた切り分け用コピーだけが Import。実例そのものは未達。元データに変更なし。
- [多段](../../crates/flow_storage/fixtures/nested.bpmn)、[内部注釈](../../crates/flow_storage/fixtures/inner-annotations.bpmn)、切り分け版の計3例。上書き防止、2か所改名、取消・再実行、別名保存、再開、印刷HTML、bpmn-moddle で所属・既定経路・逐次反復・注釈を各該当例で検査。外部再保存後差分0、BPMN20.xsd 検証9件成功。実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_edit -p flow_view -p flow_domain -p flow_storage
cargo clippy --locked -p flow_edit -p flow_view -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib --no-fail-fast -- nested_ inner_annotation annotation_ subprocess_ sub_process_ collaboration_ partner_ pool_communication toggle_
cargo test --locked -p flow_view -p flow_storage --lib -- nested_ subprocess_protects_other
cargo build --locked -p flow_app --bin flow_app
```
