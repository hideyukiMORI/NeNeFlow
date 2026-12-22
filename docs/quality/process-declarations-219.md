# #219　協調図のプロセス宣言の位置と実行指定の省略

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/219)・[ADR 0144](../adr/0144-process-declarations.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-092、ED-062、FR-016、ARC-001 / 002 / 006 / 008、RS-002 / 011 / 012、QLT-012 / 013、GIT-001〜004。適用例外なし。

flow_storage で協調宣言の位置・実行指定有無を読み、flow_domain の CollaborationScope に ID 順の検索と文書順の列挙を用意。#147 の外部図を再点検し、参加者2つと通信1本の case38 を選定。D:/NeNeFlow/outputs/219-process-declarations/ の inspect.rs で PlaneItem に Debug がなく初回ビルド失敗、項目数の照合に修正した。

- case38 は協調宣言が先頭、Process_1 は明示 false、Process_1a4wate は省略。内部参加者の参照先が一致し、図面要素は3、未対応モデルはプロセス2件、未対応図形は0。編集規則に違反なし。ReadOnly(Structure) と保存拒否と原本バイトを確認。
- partners.bpmn でプロセスの宣言を逆転し Repairs で false を省略。協調宣言を先頭・途中・末尾に移動した全3例で、宣言順と位置を復元し差分0。XML 出力、編集可否、保存形式に変更なし。

低優先度・1ジョブで以下を通過。関連20件、規約検査の負例32件。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_review
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_view -p flow_domain -p flow_storage -p flow_review --lib --no-fail-fast -- collaboration_ execution_review process_names scope_ partner_
cargo build --locked -p flow_app --bin flow_app
```
