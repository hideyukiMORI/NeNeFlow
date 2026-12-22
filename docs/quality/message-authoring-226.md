# #226　送信・受信タスクの作図

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/226)・[ADR 0151](../adr/0151-message-authoring.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-012 / 052 / 099、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_edit は既存 Task 採番を使い、flow_view はパレット、S と R のキー、既存12言語の操作案内に2種類を追加。Ctrl がある場合は従来の保存が優先。既存の配置、命名、封筒の描画、方向検査、XML、印刷を利用。名称の省略は既存図だけ許可。作図行を15に変更し、最小画面では作図行高14、下部ボタン高19。画面端、行間、下部操作の当たり判定を検証。
- D:/NeNeFlow/outputs/226-message-authoring/ で Claude /design の非表示起動時に Canvas を指定したが週間上限で助言なし。旧 ADR の検索パスを修正。flow_edit の再開テストで末尾のプールを誤って追加タスクと比較し失敗。配置規則を調べ、追加したタスクの ID と種類を確認するよう修正。テスト関数長62行を分割。Direct2D 試験コードでは Fn の状態更新エラーを RefCell で修正。
- 白紙から作図画面の配置と入力を使って見積依頼と受領を作り、2本の通信と1本の順序線を接続。逆向きを拒否、取消とやり直し、再開後 Task_3 を確認。first.png（1120×700）、minimum.png（680×420）、english.png（840×480、125%）を目視。選択説明の送受信の識別、印刷用 HTML の名称、Native 再読込の一致を確認。
- verify.mjs と verify.rs で bpmn-moddle の警告0、型と3本の両端、非起動を確認。再出力を Import、差分0、改名後1件。原本への置換不可、元バイト不変、改名後は別名保存し再読込一致。3件の BPMN20.xsd 検証が成功。送信先と受信元の同じプールで丸と矢印が重なるため後続対応。
- 低優先度・1ジョブ。関連19件（修正したテスト1件のみ再実行）、規約検査の負例32件が成功。最小画面で密な配置、実機印刷と音声出力、全体検査・統合・申請は残る。外部への通信は行わない。

```powershell
cargo fmt -p flow_view -p flow_edit
cargo clippy --locked -p flow_view -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_view -p flow_edit -p flow_storage --lib --no-fail-fast -- message_task message_preview unnamed_task task_key inclusive_key every_language parallel_tool palette_ drawing_hints business_caption pointer_hits task_id task_symbol
cargo test --locked -p flow_edit --lib -- message_task_authoring
```
