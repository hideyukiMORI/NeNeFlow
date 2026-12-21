# #127　埋め込みサブプロセス

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/127)・[ADR 0054](../adr/0054-subprocess.md)

ED-013、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

## 作業記録

- #126 の 17311c0 を引き継ぎ、開始時 CPU 12%。Claude の /design（Canvas で視覚共有）相談は週間上限のため回答なし。既存の操作系と [BPMN §10.3](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=203) を使用。[図と操作](../BPMN_COVERAGE.md)。スキーマと依存関係の追加なし。
- flow_domain の親 ID と展開状態、編集と一括移動、連動削除、レーンと参照順、flow_edit の ID 採番と取消、flow_storage の XML・DI と受入判定、flow_view の12言語のツール、選択・比較描画・SVG、flow_review の開閉差分と所属変更を更新。既存の明示参照と排他分岐の読取位置を階層に合わせた。
- cargo check --locked -p flow_edit 成功。アプリ確認で比較表の種別網羅、テーマ見本の描画引数を修正。Clippy のキー処理 62/60 行、記号描画 63/60 行は関数分割・引数整理。初回検証後、外側の工程を枠内へ動かすと所属と表示がずれる経路を検出。配置・移動を同じ判定に統一。レーン移動・所属比較も追加検証。
- 低優先度、オフライン、1ジョブ。cargo test --locked と各 --lib の対象試験を実行。編集と保存は cargo test --locked -p flow_edit -p flow_storage --lib -- subprocess_ message_ explicit_links purchase_round_trips lane_membership v1_fixture parallel_shipping bad_references の15件、表示と比較は cargo test --locked -p flow_view -p flow_review --lib -- subprocess_ every_language_has_unique_metadata tool:: print::tests new_placement threshold_is_in_screen_units の20件、追加修正後は cargo test --locked -p flow_edit -p flow_review -p flow_storage --lib -- subprocess_ transfer_and_lane align_respects purchase_files の11件が成功。重複を除き計41件。cargo fmt、cargo clippy --locked -p flow_domain -p flow_edit -p flow_review -p flow_storage -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32）、cargo build --locked -p flow_app --bin flow_app 成功。
- 白紙から実際の編集処理で出荷準備を作図し保存・再読込一致。実描画は展開 1280×720 と 680×420、折りたたみ 1280×720 で確認。Windows DPI 120 の試験 PID に対し UI Automation とキー相当メッセージを使用。7工程5経路を開き、0 キーで折りたたみ、「次へ」で外側の End_1 を選択、別名保存。原本ハッシュ不変で差は isExpanded のみ。開き直してプロパティから展開、「次へ」で内部の Start_2 を選択し取消。2図とも BPMN20.xsd と関連スキーマに適合。
- 未対応は複数段、別平面、イベントサブプロセス、呼出アクティビティ、既存の工程の所属変更。物理キー・Narrator・紙出力は未確認。折りたたみ時も外枠のサイズは同じ。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/127-subprocess に保持し、統合・必要反映後に整理する。
