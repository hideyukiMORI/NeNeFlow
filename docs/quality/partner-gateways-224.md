# #224　協調図の分岐と合流

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/224)・[ADR 0149](../adr/0149-partner-gateways.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-096 / 097、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- #223 の試用版 trial-834ca40 も D:/NeNeFlow/outputs/223-partner-tasks/ に作成。実行ファイルと12試料のハッシュを照合。trial.rs で全件 Import、編集再開、出力再解析一致、印刷 HTML 生成。01・02 は割込差1、09・10 は名称4、11・12 は配置2で配置非表示0。変更一覧101課題103コミットと増分 bundle を検証。正式配布物ではない。
- flow_domain の所属検査で排他・包含・並列を許可。flow_view で変更不可の条件を表示し、重複する読み上げ用の分岐を統合。横幅1080以上の配置・接続案内を内部プールのある協調図では F2 の案内に変更。flow_storage のテストで旧反例の並列をイベントベースに替え、分岐方向の不一致、既定経路が通信線、重複順、ゲートウェイからの通信を拒否または保護。
- D:/NeNeFlow/outputs/224-partner-gateways/ で既存の inclusive と parallel-shipping から2参加者の協調図を生成。verify.rs と verify.mjs で3例の改名、取消・やり直し、移動・削除と条件編集の拒否、原本不変、別名保存、Native 再読込と再編集、名称差2件と印刷 HTML の名称を確認。bpmn-moddle で各例の参照と所属、包含・排他の文書順2→3→6、分岐順3→2→6、既定6、方向、条件2件、並列の分岐と合流を確認。警告なし。再出力後3例とも Import、追加差分0、再保存可。9ファイルで BPMN20.xsd 検証合格。
- 分岐方向の検査処理を検索しパスを修正。Direct2D 試験で排他の高さ635と125%の組合せでピクセル数の端数が発生し変換を中止。636に修正。包含・排他で条件 mail の表示と編集抑止を確認。guide.png で修正後の操作案内を確認。縦の順序線が分岐名と重なる件は #225。
- 低優先度・1ジョブで関連60件、案内変更後に直接関連3件、規約検査の負例32件が成功。イベントベースの協調図、実機印刷、全体検査、統合・申請は未実施。

```powershell
cargo fmt -p flow_view -p flow_domain -p flow_storage
cargo clippy --locked -p flow_view -p flow_domain -p flow_storage --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo test --locked -p flow_storage -p flow_view -p flow_domain --lib --no-fail-fast -- collaboration_ partner_ pool_ _pool gateway_ inclusive_ parallel_ outgoing_ activity_default condition_ read_only_canvas
cargo test --locked -p flow_view --lib -- drawing_hints business_caption read_only_canvas
cargo build --locked -p flow_app --bin flow_app
```
