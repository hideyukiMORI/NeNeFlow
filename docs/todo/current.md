# 現在地　2026-12-20

Flow。公開リポジトリ hideyukiMORI/NeNeFlow。製品名は仮称。統合状態は Issue / PR を参照。

- flow_storage の InputPair::open は新旧ファイルを読取専用で各32 MiBまで取得する。
- InputPair::parse_bpmn は名前空間、上限、単一プロセスの ID・順序フロー参照を検査し、条件本文と言語を抽出する。
- flow_review::review_flows は同一由来の確認と所属 ID の一致を要求し、順序フローごとの条件・言語・接続先に加え、同じ排他分岐の既定と文書順・明示順を比較する。片側だけの ID は保留する。ReviewReport に両側の未対応要素と式の未評価件数がある。
- flow_domain::ChangeSet は対応済みの1本の条件と図形の比較。BPMNEdge の折れ点と条件変更を実ファイルで同時検証済み。

## 変更表

FR-004〜006。ReviewReport::changes と count で変更項目別の一覧と件数を取得可能。ReviewReport の表示で日本語の根拠・新旧値を確認できる。開始・終了イベント、タスク、排他分岐の名称も比較する。ノードの矩形は名称と独立に比較する。
ReviewSession は要求の差し替え、取消通知、遅延結果の破棄に対応。読取・解析・照合で同じ要求の中止を確認する。flow_app::ReviewWorker は1組を実行し、待機入力を最新1組に制限する。Windows の独自描画画面（ADR 0020）で選択・入替・確認・比較・中止・変更表の閲覧と配置の非表示が可能。成功値は ReportText（全件・絞込各16 MiBまで）。解析失敗は新旧・行・列と日本語の理由を示す。図の描画、保存、性能計測は製品に未実装。[独自描画の設計例](../design/README.md)は別途閲覧できる。
