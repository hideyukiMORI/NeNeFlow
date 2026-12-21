# #222　協調図に含まれる各内部プールの縦横指定

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/222)・[ADR 0147](../adr/0147-pool-orientation.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-093 / 095、ARC-001 / 002 / 008、QLT-012 / 013、GIT-001〜004。適用例外なし。

- D:/NeNeFlow/outputs/222-pool-orientation/ の before.rs で #147 の case38 の2図形だけを変えた5例を生成。4f536ab では両方省略のみ Import。片方明示、縦横混在、数値指定はいずれも ReadOnly(Attribute)。ローカルの BPMNDI.xsd に既定値がないことを確認。調査時のワイルドカード付きファイル指定はディレクトリ指定に修正。
- flow_domain の内部プールに個別の向きを保持。flow_storage で既存の真偽値正規化後に値を解析し、未知値を false として扱わず保護する。flow_review の配置差に指定有無と向きの変更を含めた。省略から横・縦への各変更で配置差が2件、配置非表示では0件。外部プールや単独の内部参加者とレーンの従来動作を対象テストで確認。
- verify.rs、verify.mjs で省略、横と省略、横と縦、数値の縦と横の4例を改名・別名保存。元ファイル置換拒否、原本不変、Native として再読込一致、印刷用 HTML に参加者名あり。bpmn-moddle で所属、名前、向き、警告0を確認し、再出力で4例とも Import・差分0・再保存可能。4例の各3段階、計12ファイルで BPMN20.xsd 検証合格。不正値は読取専用。向きの切替操作や自動再配置、実機印刷は対象外。
- 低優先度・1ジョブ。関連34件、規約検査の負例32件が成功。全体検査・統合・申請は未実施。

```powershell
cargo fmt -p flow_domain -p flow_storage -p flow_review
cargo clippy --locked -p flow_domain -p flow_storage -p flow_review --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_domain -p flow_storage -p flow_review --lib --no-fail-fast -- pool_ _pool participant_ collaboration_ orientation_ boolean_attributes vertical_ horizontal_ marker_
```
