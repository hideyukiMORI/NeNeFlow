# #228　取引先の返信と期限を待つ協調図

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/228)・[ADR 0153](../adr/0153-partner-waits.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-052 / 096 / 097 / 101、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- #227 追加確認。trial-85ccb8b の17例で編集開始・出力再読込・印刷データ生成に成功。比較1→2で割込1件、9→10で名前4件、11→12で配置2件、13→14で名前1件。
- flow_domain の collaboration で複数プロセスにイベントベースの分岐・中間メッセージ受信・中間タイマー・強制終了を許可。通信線は順序線に数えない。flow_storage の [例](../../crates/flow_storage/fixtures/partner-waits.bpmn) と受信タスク版で改名と期限変更をそれぞれ差分1件として確認。同一参加者内の通信、方向違い、不正な参照、起動、追加入力、越境、タイマー宛、待機種類の混在を保存させない。
- 最初の比較試験は外部XMLを自形式専用の read_bpmn に渡し失敗。inspect に修正。混在例の生成を改行に依存しない方法へ変更し、複雑度11の指摘で検査処理を分割。関連30件成功、試験修正後は対象2件成功。Clippy・規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/228-partner-waits/ の verify.rs と verify.mjs で原本上書き禁止、構造固定、2か所改名、取消・再実行、別名保存、再開、印刷HTML、bpmn-moddle の参照・P1D・分岐順・強制終了、外部再保存後の差分0件を2例で確認。元・保存・再保存6件の BPMN20.xsd 検証成功。通信線自身の messageRef は別課題。実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_domain -p flow_storage
cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_domain --lib --no-fail-fast -- collaboration_ partner_ event_gateway message_task message_event timer_ wait_ pool_communication
cargo test --locked -p flow_storage --lib -- partner_waits
cargo build --locked -p flow_app --bin flow_app
```
