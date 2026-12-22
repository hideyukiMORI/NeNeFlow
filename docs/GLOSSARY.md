# 用語集 — NeNe Flow

> Status: normative（規範）/ 2026-12-19 初版
> ここに載っている語は、コード・ドキュメント・Issue で**同じ意味**で使う。同義語を発明しない。

| 語 | 意味 | 型／場所 |
| --- | --- | --- |
| ユーザータスク | 人がアプリを使って行う作業。左上に人の記号 | `NodeKind::UserTask` / `userTask` |
| サービスタスク | サービスやアプリによる処理。左上に歯車 | `NodeKind::ServiceTask` / `serviceTask` |
| 並列分岐・合流 | すべての入力を待ち、すべての出口へ進む＋印のゲートウェイ | `NodeKind::Parallel` / `parallelGateway` |
| 排他分岐 | 分岐時に1つの出口を選ぶ×印のゲートウェイ。合流時は他の入力を待たない | `NodeKind::Exclusive` / `exclusiveGateway` |
| 包含分岐・合流 | 条件により複数の経路を選べる円印のゲートウェイ。到達し得る経路を合流させる | `NodeKind::Inclusive` / `inclusiveGateway` |
| 結果（outcome） | 期待される成功・失敗を表す閉じた型 | `*Outcome` |
| 拒否理由（rejection / failure） | 結果に添える閉じた理由の集合 | `*Rejection` / `*Failure` |
| ポート（port） | 中核がプラットフォームを使うための型のある窓口 | `*Port`（application） |
| アダプタ（adapter） | ポートの実装。プラットフォームに触れてよい唯一の場所 | `*Adapter` |
| 合成ルート | 依存を結ぶ唯一の場所。端末と終了コードを持つ | `flow_app` |
| 反映（render） | 決まった値を UI 部品へ写す操作。UI 状態を変えてよい唯一の場所 | `render*`（UI） |
| 隔離区画 | 可変性を許した唯一の場所 | ARC-005 の表 |
| 規約検査（conformance） | NeNe Flow 固有の自作ゲート | `eng/conformance.py`（CNF-NNN） |
| waiver | 1 つの規則に対する期限付きの狭い例外 | `docs/waivers/WVR-NNNN-*.md` |
| 機械強制の状態 | active / planned / 不能 / 不採用 | `docs/QUALITY_GATES.md` の強制マトリクス |
| negative proof | ゲートが意図した規則で落ちることの実測 | `docs/quality/gate-proofs.md` |
| ChangeSet | 対応済みの順序フローの条件・配置の比較結果 | flow_domain::ChangeSet |

## 使ってはいけない語

`Manager` / `Helper` / `Util` / `Utils` / `Common` を型名の語尾に使わない（RS-010）。
役割を語る名前が思いつかないときは、その型が 2 つの責務を持っている可能性が高い。
