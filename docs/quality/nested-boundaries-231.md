# #231　内側の境界と空のレーン集合

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/231)・[ADR 0156](../adr/0156-nested-boundaries.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-103 / 104、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- flow_domain の Attachment と Process の名称限定判定を修正。付着先と親が異なる図、位置ずれ、未対応の起動条件、実際の行との組合せは保護。空の laneSet は Declaration で明示し ID・名称を保持する。flow_storage の LaneSet で単独プロセスの1組だけを認識し、Output で再出力。最初の行を加えたときは通常の集合に移行。
- 関連86件（編集5、保存81）成功。未知要素の検査では対応した laneSet の代わりに未対応の auditing を使い、従来通り未対応1件と確認。Clippy の複雑度11の指摘は行追加後の検査を分離。変更後2件と Clippy・規約検査（負例32件）成功。
- D:/NeNeFlow/outputs/231-nested-boundaries/ に #147 case12 原本のコピーを取り、加工せず verify.rs と verify.mjs を実行。#230 時点の Structure から Import に変化。原本ハッシュ不変。編集規約合格、非対応要素0、編集開始、上書き防止、構造固定、2件改名、取消・再実行、保存、再開、印刷HTMLを確認。bpmn-moddle で空集合、境界2件の付着先、逐次反復、既定経路、条件 foo、注釈の所属を照合。再保存後の差分0件、BPMN20.xsd 検証3件成功。
- 同ディレクトリ ledger/ で #198 の ledger.rs を再ビルド。原本・外部再保存版・#230 の内部注釈例・#229 の受信タスク版の4件に初版を登録。改名だけで業務差分1件ずつ。改訂理由、担当と手順書の引継ぎ、期限・見直し記録、旧版の下書き復元、原本保護を確認。バックアップから復元した4項目とファイル全バイト一致。全試料の再試験、実機印刷、全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_domain -p flow_storage
cargo clippy --locked -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_edit --lib --no-fail-fast -- lane_ _lane boundary_ _boundary nested_ unknown_content_ attachment_
cargo test --locked -p flow_storage --lib -- empty_lane_set
cargo build --locked -p flow_app --bin flow_app
```
