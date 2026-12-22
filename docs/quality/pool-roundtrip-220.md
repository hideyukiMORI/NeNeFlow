# #220　複数の内部プール間の通信図を別名保存

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/220)・[ADR 0145](../adr/0145-pool-roundtrip.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-006 / 062 / 092 / 093、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_domain で内部参加者、空のプロセス、宣言の一対一と所有者、異なる参加者間の通信、単一平面の配置を確認。flow_storage で組立後に保護を判定し、個々のプロセス名、実行指定の明示有無、宣言位置、参加者の参照を既存の XML 出力で復元。未対応の構造や属性、実行指定 true、未知の拡張は保護を続ける。
- flow_edit で既存要素の改名、移動、経路調整と接続先の変更を許可。flow_view の新規配置、接続追加、削除、レーン追加と新規接続ハンドルを無効化。
- [自作図](../../crates/flow_storage/fixtures/pool-communication.bpmn)は Z、協調、A の順序とプロセス名を維持。参加者名と通信名の変更は2件。自己宛通信、所属重複、未知属性、実行指定2種、工程、拡張、通信欠落の8例を拒否または読取専用とした。
- D:/NeNeFlow/outputs/220-pool-roundtrip/ の inspect.rs、verify.rs、verify.mjs で #147 case38 を確認。#219 の未対応モデル2件が0件になり Import。原本への置換を拒否、試験前後で元バイト一致。追加・削除・自己宛接続を拒否。取消と再実行を確認。改名、移動、折れ点追加、方向反転の4例で別名保存後 Native・再読込一致・印刷 HTML 内の両名称を確認。bpmn-moddle で参照と図形数を照合、警告0、再出力後に4例とも Import・差分0・再保存可能。元図、未編集出力と4例の往復を含む10件の BPMN20.xsd 検証成功。
- Direct2D で frame220.png を生成し、印刷と別名保存、選択時の改名、構造変更の抑止を確認。選択中の内部プールが「外部プール」と表示され、画面上で参加者名を読めない問題が残る。後続対象。プリンター実機は未確認。
- Clippy で初回に関数長65行、次にテストの複雑度12を検出。フローの組立、XML 期待値を独立関数に分けて再確認。調査時の PowerShell ワイルドカード付きパスをディレクトリ指定に修正。

低優先度・1ジョブ。新規2件を先行確認後、関連36件と規約検査の負例32件が成功。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage -p flow_edit
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage -p flow_edit --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_storage -p flow_edit -p flow_view -p flow_app -p flow_domain --lib --no-fail-fast -- pool_ _pool collaboration_ participant_ partner_ message_flow message_event_intermediate connection_handles process_names scope_ execution_review
```
