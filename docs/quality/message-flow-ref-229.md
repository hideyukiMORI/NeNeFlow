# #229　通信線のメッセージ参照

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/229)・[ADR 0154](../adr/0154-message-flow-ref.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-096 / 101 / 102、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- #228 の図に messageFlow 自身の messageRef を加えた。flow_storage の QName 正規化、Connection から SequenceFlow への変換と再出力、flow_domain の既存メッセージ ID 集合との照合を拡張。新規接続は指定なし、再接続では参照を維持。flow_review の ChangeKind::MessageRef で、線の ID と旧新の参照先を表示。
- 同じ名前の線の参照だけを変更・追加・削除し、両方向の比較で業務差分各1件。単独プロセスの再接続、協調図の改名、受信側と異なる参照を確認。別名前空間・参照先の型違い・不明・空・順序線への誤指定は読取専用。解析不能な QName は既存のノードと同様、外部照合で保存を拒む。
- 関連73件（編集5、比較9、保存59）成功。Clippy の複雑度13の指摘後、比較表検査を分離して対象3件、Clippy、規約検査（負例32件）成功。D:/NeNeFlow/outputs/229-message-flow-ref/ の verify.rs と verify.mjs で中間受信・受信タスクの両方を検証。原本不変、改名、取消・再実行、印刷HTML、再開、bpmn-moddle で両参照と宛先・分岐・期限の復元、再保存後の差分0件、BPMN20.xsd 検証6件成功。
- メッセージ定義名の変更検出、新規の参照設定、実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo check --locked -p flow_app
cargo fmt -p flow_review -p flow_domain -p flow_storage
cargo clippy --locked -p flow_review -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_review -p flow_edit --lib --no-fail-fast -- message_ partner_ collaboration_ qualified_ review_ reconnect_ compare_ comparison_
cargo test --locked -p flow_storage --lib -- message_flow_ref
cargo build --locked -p flow_app --bin flow_app
```
