# #223　工程を含む協調図の改名

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/223)・[ADR 0148](../adr/0148-partner-tasks.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-006 / 062 / 093 / 095 / 096、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- [受付と現場の図](../../crates/flow_storage/fixtures/partners.bpmn)を #221 時点で ReadOnly(Structure) と確認。flow_domain で開始・終了・タスクの平坦な構造、参照先、別参加者間の通信と同一プロセス内の順序線を検査。flow_storage はモデルを所属ごとに一度だけ振り分け、単独プロセスと同じ出力で順番・既定経路・説明文を復元する。#176・#219 の対応例を再読込一致の検査に更新し、未対応構造や実行指定の反例を追加。
- flow_edit で工程を含む協調図の編集は名称に限定。flow_view は移動・折れ点・接続・条件の操作と該当する案内を抑止。背景移動は維持。D:/NeNeFlow/outputs/223-partner-tasks/ の partner.png で修理依頼書を選択し、操作表示と案内、参加者、作業、順序と通信を確認。
- verify.rs と verify.mjs で基本、プロセス順逆転と協調宣言の移動、両工程のプロセス説明、汎用・ユーザータスクの4例を確認。各例でプール、工程、順序線、通信名を変更して差分4件。移動、削除、越境付替えを拒否。取消・やり直し、原本保護、別名保存後の Native 再読込一致、再編集開始、印刷 HTML の6名称を確認。bpmn-moddle で所有者、参照先、図形と線9件、警告0、再保存後は各例とも Import・差分0。各3段階の計12ファイルが BPMN20.xsd 検証を通過。未知属性と実行指定 true は読取専用。
- 調査時の旧ファイル名の指定を修正。テストの引用範囲が関数宣言の次行からだったため修正。set.rs で #176 の5例を照合し、読取専用でも改名限定の判定が真になる点を修正。再確認で MIWG A.4.0、A.4.1、bpmn-js case54 は読取専用・編集拒否、case38 は従来の通信図、partners のみ名称限定。全例原本不変。
- 低優先度・1ジョブで関連75件、規約検査の負例32件を通過。最後の読取専用判定の変更後は静的検査とビルド、5例と画面の確認。複数レーン、入れ子、ゲートウェイを含む協調図の編集、実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_edit
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_storage -p flow_edit -p flow_view -p flow_domain --lib --no-fail-fast -- collaboration_ partner_ pool_ _pool participant_ subprocess_ activity_default inclusive_ outgoing_ data_object_ scope_ vertical_ read_only_canvas connection_handles nudge_
```
