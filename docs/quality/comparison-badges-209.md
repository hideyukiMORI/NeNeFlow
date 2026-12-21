# #209　比較画面の変更番号の重なりを避ける

2026-12-21 JST　[Issue](https://github.com/hideyukiMORI/NeNeFlow/issues/209)・[ADR 0134](../adr/0134-comparison-badges.md)　PM-002、FR-014、ARC-001 / 002 / 004 / 006 / 008 / 009 / 010 / 011、RS-002 / 011 / 012 / 016、QLT-008 / 012 / 013、GIT-001〜004。適用例外なし。0d4db69 からの開発版。未統合。

[始点記号 #208](sequence-markers-208.md) の gateway.bpmn と activity.bpmn を比較。最小幅680で3経路と起点の変更番号4個が重なった。flow_view の比較描画で左右別に占有範囲を取り、図形・線・先に置いた番号を避ける。動かした番号は引出線で結び、選択は色と描画順だけを変える。内部プールは枠線と名称、展開中のサブプロセスは枠線と見出しを確保。画面座標だけに適用する。

- 非表示の Claude /design は Canvas を指定したが週間上限で回答なし。初回の引数5個を Clippy が検出。描画先と色、比較対象と状態をまとめて解消した。
- 単一ジョブ・低優先度で cargo fmt -p flow_view、cargo clippy --locked -p flow_view --no-deps --tests -- -D warnings、python -B eng/conformance.py（負例32件）、cargo test --locked -p flow_view --lib -- badge_ badges_ diagrams:: internal_pool_ section_navigation sequence_marker（11件）、cargo build --locked -p flow_app --bin flow_app が合格。
- D:/NeNeFlow/outputs/209-comparison-badges の after209*.png に Direct2D で出力。1280×720 と680×420で番号と線を確認。最小画面で1から2へ変更を選び直し、番号4個の位置が左右とも保たれ、強調対象が切り替わった。[協調図 #203](collaboration-comparison-203.md) の2プールの比較でも左の名称と右の番号を確認した。
- 局所的に80pxまで探索する。置ける空間が全くない密集図では従来位置を枠内に収めて使うため重なりが残り得る。選択番号を最後に描く。引出線同士の交差は許容。全体ゲートは未実施。
