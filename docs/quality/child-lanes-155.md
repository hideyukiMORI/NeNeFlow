# #155　単一親と子レーンの保持

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/155)・[ADR 0082](../adr/0082-child-lanes.md)

ED-041、ED-003〜008、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。waiver なし。

[AutoResize.lanes.bpmn](https://github.com/bpmn-io/bpmn-js/blob/bef92a29c45cd40a59f10136c9ccc2941396fc20/test/spec/features/auto-resize/AutoResize.lanes.bpmn) は親1行、childLaneSet、名前付き子1行と工程2件。Semantic.xsd で childLaneSet は tLaneSet。xsi:type を明示した同じ型だけ既存の QName 照合で正規化する。親と子で上端・下端・右端を確認し、親の所属重複、追加親、多段の子、縦、未知型などは保護する。

- [自作図](../../crates/flow_storage/fixtures/child-lanes.bpmn) は名前付きの親と集合、異なる高さの子2行。親の枠・ID・ラベルを保持し、子の改名・並べ替えと工程所属に既存の編集処理を使う。子の増減はUI・ドメインで保護。親は選択対象外。#150 の注釈のみの図でも印刷メニューが有効になるよう共通の has_drawing を使用。
- 幅96の見出しと開始イベントまでの距離38の衝突に対して、子レーンは最左の工程までの余白を基に見出し幅を決定。画面・当たり判定・印刷共通。[1280×720](../design/Child-155.png)、680×420、公開図900×520の描画を確認。公開図は見出しが3行になり、開始イベントとは非重複。親枠と子の数を印刷 HTML でも照合。実紙印刷なし。#150 の /design 週間上限中は既存部品を使用。縮小時の右欄で改行名の2行目の一部しか見えない件は別途対応。
- D の trial と resize で各図を別名作成し Native 再読込、bpmn-moddle で再出力、Import で Process 一致。25 ID・平面7件と17 ID・平面6件、警告なし、原本ハッシュ不変、XSD 各3段階成功。前回の他24件と合わせて15件編集可・7件読取専用・3件停止。
- 低優先度・直列。cargo fmt、cargo clippy --locked --no-deps --tests -- -D warnings（flow_domain、flow_edit、flow_storage、flow_view）、python -B eng/conformance.py（負例32件）、cargo build --locked -p flow_app --bin flow_app 成功。初回の SVG 出力の複雑さ11はレーン描画分離で解消。`cargo test --locked -p flow_storage -p flow_view -p flow_edit --lib -- child_lane lane_declaration_order lane_member_order orientation_ uneven_lane participant_ transfer_and_lane_reorder v1_fixture` 20件合格。配置・所属の不整合と型の偽装を保護し、クリック、編集権限、改名、順序変更、旧形式のバイト一致を確認。

全体ゲート、PR、統合、公開は未実施。前の課題から順に統合し差分を分ける。追加 worktree なし。未統合の試験資料は D:/NeNeFlow/outputs/155-child に保持し、統合・必要反映後に整理する。
