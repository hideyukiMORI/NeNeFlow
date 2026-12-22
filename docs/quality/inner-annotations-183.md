# #183　サブプロセス内のテキスト注釈と関連線を所属先に合わせて表示する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/183)・[ADR 0110](../adr/0110-inner-annotations.md)

ED-069、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 変更

flow_storage の reference_index で親階層に応じて注釈と本文の開始・終了を追跡。工程・関連線・注釈の親 ID が同じ場合に関連線を復元。flow_domain の Artifact に親を持たせ、工程と同じ非表示判定を使う visible_artifacts を追加。flow_view の描画・全体表示範囲・SVG に適用。入れ子の注釈は閲覧に限定し、出力時に直下へ移すことも禁止。flow_edit と印刷の既存試験は直下の親を None と明示。

## 試験

- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py。初回は読取分岐の複雑度12と復元65行。本文開始と起点の一覧作成を分離し、次の複雑度11でグループの判定も分離。検査と cargo build --locked -p flow_app --bin flow_app 成功。
- [自作図](../../crates/flow_storage/fixtures/inner-annotations.bpmn)で二階層の注釈と点線を宣言順を変えて配置。D の corpus.exe で全展開、内側のみ閉、外側閉の表示対象が4・2・0件。3件 XSD 合格。[bpmn-js copy-paste](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/copy-paste/basic.bpmn) で注釈と線が0→2件、図の未対応数は2→0。4件とも読み取り専用を維持し、編集再開・保存を拒否、原本不変。
- first で [109%の自作図](../design/Annotations-183.png)、2通りの折りたたみと公開図の foo を目視。試験追加後の Clippy で複雑度12、2か所の本文検査を配列比較に変更。40%で注釈高12に余白4を取ると本文が出ず、second で余白を減らしても省略記号だけ。third で1行分の高さ14を確保して元の矩形でクリップし「倉庫で照合」と「箱 &…」を確認。ほか4枚は各回で画像ハッシュ一致。極小の注釈は拡大が必要。Claude /design は #182 で週間上限。
- 最終 fmt、Clippy、規約検査と cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- annotation association_review nested_review group_ subprocess_ viewport::。32件と違反例32件成功。階層違いの線を表示しないこと、既存の直下の保存と移動・削除・取り消しを含む。オフライン、低優先度、1ジョブ・1スレッド。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/183-annotations に保持し、統合・必要反映後に整理する。
