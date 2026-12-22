# #193　エラー終了と割り込み境界エラーの定義と参照を保持する

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/193)・[ADR 0120](../adr/0120-error-events.md)

ED-079、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[MIWG B.2.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.2.0.bpmn) で境界エラーとエラー終了を1件ずつ復元。未対応モデル要素27→25。未対応図要素6のため ReadOnly、編集再開・保存不可を維持。#189 と #191 の自作図は編集再開と保存・再読込に成功。元のバイト列はすべて不変。

- [OMG BPMN 2.0.2](https://www.omg.org/spec/BPMN/2.0.2/PDF) 表8.41・§10.5 を参照。flow_domain は境界エラーの非割込指定を編集拒否。工程の共通参照欄・文書定義と ID 予約、flow_storage の QName と読書き、flow_edit の採番、flow_review の比較、flow_view の表示・印刷と12言語の種別名を変更。定義だけの変更は比較対象外。
- cargo fmt -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view → cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。初回は projection 2か所で ErrorEnd の分岐漏れ。明示して成功。テスト追加後は複雑度11を検出。参照先を組にしても11だったため、改名と保存を別試験に分けて同検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_edit --lib --no-fail-fast -- escalation_ message_refs intermediate_event_ids boundary_event global_call signal_ error_event error_ids error_refs terminate_end every_language。49件と規約違反例32件成功。参照の有無、別種・外部・開始・非割込・不明属性の保護、比較、印刷、ID発行を確認。低優先度・オフライン・1ジョブ・1スレッド。
- [自作図](../../crates/flow_storage/fixtures/error-events.bpmn)は DocumentFile で Import（7工程4経路）→保存→Native、編集再開。bpmn-moddle で30 ID・11図形と線、共有参照、E-504 と日本語名、既定の割込を照合。警告なし、再出力後も Import・全モデル一致。3ファイル XSD 成功。[150%の実画面](../design/Errors-193.png) と61%の境界選択で稲妻の塗りと外周、タイマーとの併存を確認。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/193-errors に保持し、統合・必要反映後に整理する。
