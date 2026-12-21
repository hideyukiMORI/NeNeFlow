# #202　出荷指示の変更を見つける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/202)・[ADR 0128](../adr/0128-annotation-review.md)　FR-001〜008 / 010、ED-036 / 069 / 083、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[出荷図](../../crates/flow_storage/fixtures/annotated-shipping.bpmn)の注意書きだけ「要冷蔵」から「要冷凍」に変えると、#201 では外部2ファイルでも台帳の現行版と下書きでも変更0件。今回の変更で両方1件。工程との関連だけを Task_3 から Task_2 に変えた別の試験も両方1件で、関連の両端を ID で確認できる。すべて Import。台帳を開き直して配置を除いた変更表が外部比較の全文と一致し、原本バイトも不変。

![出荷指示の改訂を小さい画面で確認](../design/AnnotationReview-202.png)

- flow_review が Artifact から比較用の AnnotationValue を取り出し、ID 順で工程の後に表示。同じ ID で種別または親が変わる場合、片側だけの場合は対応確認待ち。関連の再接続は旧新の両端を示し、業務上の意味は推測しない。重複は比較を止め flow_app で理由を表示。flow_view の縮小図に注釈は描かず、別の図形に番号を付けない。保存形式は不変。
- 既存の入力診断では、出荷図でモデル2件・図形2件が引き続き対象外。注釈と関連の一部属性を比較しても配置や拡張まで検証できない。未解釈の注釈・グループ、点線の経路、図形参照、文書全体の一致は対象外。
- cargo fmt -p flow_review -p flow_storage -p flow_view -p flow_app → cargo clippy --locked -p flow_review -p flow_storage -p flow_view -p flow_app --no-deps --tests -- -D warnings → python -B eng/conformance.py → cargo build --locked -p flow_app --bin flow_app。テスト追加後に静的検査と cargo test --locked -p flow_review -p flow_storage -p flow_view -p flow_app --lib --no-fail-fast -- annotation_ annotations_ outer_notes documentation_review purchase_files japanese_report layout_filter section_navigation report_limit hide_layout_preserves uncertain_identity identical_pair cancelled_comparison。アプリ2、比較4、保存19、表示3の計28件、規約違反例32件成功。本文なしと空、既定値明示、再採番、型違い、重複、配置のみ、[入れ子の注釈](../../crates/flow_storage/fixtures/inner-annotations.bpmn)の本文と所属先の違いを含む。
- D:/NeNeFlow/outputs/ の 201-documentation-review/shipping、202-annotation-review/shipping と link に compare.rs と report.txt。rustc --edition=2024 でビルドし ReviewWorker まで試験。Direct2D で1280×720と680×420を確認。手動操作は未実施。Cargo は低優先度・オフライン、1ジョブ、試験1スレッド。追加作業コピーなし。統合前のため D の検証記録を保持。全体ゲート、PR、統合、公開は未実施。
