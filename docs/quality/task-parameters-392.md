# 関連を描く前にタスクの入出力を定義する

2026-12-23 JST　[#392](https://github.com/hideyukiMORI/NeNeFlow/issues/392) · [親 #361](https://github.com/hideyukiMORI/NeNeFlow/issues/361) · [ADR 0181](../adr/0181-task-parameters.md) · [受入表](process-modeling-206.md)

PM-001・002、ED-006・112〜118・129、ARC-001・002・008・010、RS-002・007・011・012、QLT-001・012・013、GIT-001〜004。例外なし。基点は [PR #391](https://github.com/hideyukiMORI/NeNeFlow/pull/391) の 9b8ff66。手元638件と [修正後の CI](https://github.com/hideyukiMORI/NeNeFlow/actions/runs/51259499919) の成功、#390 終了、main 同期、試験用実行物と生画像の整理を確認。

## 原因と変更

- flow_storage の take_data と resolved_count が関連数ゼロのとき解決済みの項目を未対応件数に残していた。関連先の確認と項目の計数を分離。単一プロセス直下の通常・ユーザー・手動タスクで property と ioSpecification のどちらか一方でも両方でも扱う。同じ型判定を新規作成にも使う。関連付きの既存範囲、外部照合、保存時の再解析を維持。
- flow_domain で指定方向の集合に必須の項目を末尾追加し、IoSpecification::new で既存の条件と同時に検査する。初回は入力・出力の集合を各一つ作る。逆方向に集合が複数あっても変更しない。項目だけで図全体の配置を固定せず、項目を持つ工程の削除を防ぐ。
- flow_edit の Edit::AddParameter で採番、所属と項目の一括追加、取消と再実行を行う。Parameter_n は状態を含む既存の文書内 ID と照合し、取消後の別操作でも再利用しない。XSD と依存関係は変更なし。

## 試行と検証

BelowNormal、CARGO_BUILD_JOBS と RUST_TEST_THREADS は各1。確認対象は入出力・プロパティと状態・関連・編集履歴・保存境界。

1. 初回ビルドで既存の check_data_edit の可視性不足を検出。編集モジュール内だけで共有。初回の編集試験2件はタスク名を省略して EmptyName となり、必須名を試験データに指定した。Clippy で保存と編集の試験が複雑度17と14に達したため、出力追加と再開後の確認を分け、変更した2件を再確認。
2. `cargo test --locked -p flow_storage -p flow_edit --lib --no-fail-fast -- task_io_ property_state_ data_links_ task_parameter_` の対象は修正後に保存27件と編集2件が成功。未解決の端、集合の誤り、属性追加、順序違反、対象外の型で保存拒否を確認。既存の状態 ID との衝突、入力集合が複数ある場合の拒否、反対側の集合・任意項目・実行中参照の維持を検査。
3. `cargo fmt -p flow_domain -p flow_edit -p flow_storage`、`cargo clippy --locked -p flow_domain -p flow_edit -p flow_storage --no-deps --tests -- -D warnings`、`python -B eng/conformance.py`（違反例32件）、`cargo build --locked -p flow_app --bin flow_app --message-format=json` が成功。
4. D:/NeNeFlow/outputs/392-task-parameters/ でビルドしたライブラリに verify.rs をリンクし、通常タスクの入力1件、入力2件と出力1件、手動タスクの出力1件を白紙から作成。DocumentFile の作成・再開後に元のモデルと一致。前二者の比較で TaskIo が1件。3図の印刷プレビュー HTML に工程名があり、項目 ID の露出がなく、元ファイルのバイト列に変更なし。
5. verify.mjs で bpmn-moddle に読み込み、警告0、集合の参照先と順序を照合し再出力。3図とも Flow で別名取込可能、仕様が同一で比較差分0。再編集後の取消で復帰。前後の計6ファイルを .NET の XmlSchemaSet と BPMN20.xsd で検証して全件適合。
6. 入力だけの版を台帳に登録し、両方向の版を下書きから発行。旧版を下書きに復元し、バックアップから別台帳を復旧。現行版、下書き、再開時の全記録とファイルのバイト列が一致。

## Draft での確認

[PR #393](https://github.com/hideyukiMORI/NeNeFlow/pull/393) の初回必須検査は flow_edit の data_properties_guard_scope_and_target で停止。従来の試験が線のないプロパティだけで改名専用の図を代用していた。ADR 0181 に沿って実際に入力関連を結んだ図で従来の全拒否条件を確認し、関連前の図で参照編集の可否、ストア配置後のプロパティ保持と所有タスクの削除拒否を追加で確認した。製品コードは変更せず、flow_edit の Clippy と対象試験1件に合格。

## 残件

画面での項目編集、関連線の作成・変更・削除、複数の所属先の指定、項目の型や代入は未完。関連付きの図では改名制限を維持。実機印刷と他製品全般の相互運用は未確認。必須検査と統合の結果は PR と親 Issue に記録する。
