# #221　内部プールの見出しと種類

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/221)・[ADR 0146](../adr/0146-pool-labels.md)・[受入表](process-modeling-206.md)

PM-001・002、ED-062 / 093 / 094、ARC-001 / 002、QLT-012 / 013、GIT-001〜004。適用例外なし。flow_view のみ。XML とアクセス権は変更なし。

- #220 の frame220.png では左端の内部プール名がツール欄の下に隠れ、種類も外部と表示。D:/NeNeFlow/outputs/221-pool-labels/ で Claude の /design に Canvas での視覚共有を明示して非表示で照会したが、週間上限で回答なし。既存の比較画面の位置を流用。
- 見出し余白76、幅70、高さ18を投影に集約。初回改名にも備えて内部プールがあるときは全体表示で余白を確保し、見出しを選択可能にした。変更番号との衝突判定と印刷 SVG も同じ寸法。枠の内側は工程を優先。種類、選択説明と資料の名称補完では同じ所属を使用。既存12言語の内外区分を確認。
- Clippy で見出し関数の移動後に変更番号の旧参照、SVG 描画の長さ63行、分割後の不要変数を順に検出し修正。追加調査でワイルドカード付きパスが検索対象にならず、ファイル名で確認。
- 低優先度・1ジョブで関連42件、規約検査の負例32件を通過。Direct2D の出力を目視。named.png（日本語1024×700）と small.png（英語680×420、150%）で依頼者と発注書、プロパティの内部区分を確認。partners.png では読取専用図の受付と現場が見え、external.png では従来どおり外部プールの名称が中央。選択説明も一致。印刷 HTML の依頼者の中心 (167,187) が枠左端208より左にあることを検証。実機印刷、音声出力、極端な縮小や長名の全表示、全体検査、統合・申請は未確認。

```powershell
cargo fmt -p flow_view
cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings
python -B eng/conformance.py
cargo build --locked -p flow_app --bin flow_app
cargo test --locked -p flow_view --lib -- pool_ _pool collaboration_ grid_ viewport every_language badge_space print::
```
