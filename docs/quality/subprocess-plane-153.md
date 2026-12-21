# #153　折りたたみサブプロセスの独立した内訳図

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/153)・[ADR 0080](../adr/0080-subprocess-plane.md)

ED-039、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

#127 の埋め込みサブプロセスと [SetColor.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/modeling/SetColor.bpmn) を照合。主図に通常の展開図と折りたたみ図が一つずつあり、後者の内訳だけが次の平面にある。flow_domain は所有者を保持し、工程・線の親子関係から平面を分け、各平面内の相対順を保つ。親の移動・レーン移動で別平面の座標を変えない。flow_view は主図での直接展開操作を無効化する。内訳専用の閲覧・編集画面は未対応。親を削除すると内訳も削除し、取消で復元する。

- [試験図](../../crates/flow_storage/fixtures/subplane.bpmn) と公開15を D の trial と setcolor で DocumentFile::open → 別名作成・Native 再読込 → bpmn-moddle 再出力 → Import まで検証。29 ID・主図5・子図7件、26 ID・主図9・子図1件。両方とも2図のまま Process 一致、元のハッシュ不変、警告なし、XSD 各3段階合格。追加図の拡張や複数の内訳図は保存しない。
- #148 の25件のうち2図あるのは15と19のみ。19 は依然 ReadOnly(Diagram)。D の set.exe で19の試験用コピーから group・category とグループ図を取り除くと ReadOnly(Attribute)。さらに isExpanded を false と明記すると Import になった。前回の他23件と合わせて13件編集可・9件読取専用・3件停止。
- 低優先度・直列。cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。初回の count_unsupported 複雑さ11・63行、finish 63行は図属性処理と参照照合の分離で解消。`cargo test --locked -p flow_storage -p flow_edit -p flow_view --lib -- subplane_ subprocess_ diagram_attributes_ plane_order_ v1_fixture` 20件成功。親移動・追加、削除と取消、レーン移動、開閉可否、主図と子図の混在・不正な所有者・追加の図属性、既存図の保護を確認。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/153-subplane に保持し、統合・必要反映後に整理する。
