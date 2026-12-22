# NeNe Flow ロードマップ

[製品構想](VISION.md)を実現する順序。2026-12-21 改訂、[計画 #67](https://github.com/hideyukiMORI/NeNeFlow/issues/67)。期限は未設定。各段階は下記の利用場面を実機で確認し、該当 Issue に結果を残して閉じる。機能の実装と配布版の公開は別に管理する。

**初回 Store 申請までの優先順**　[#206](https://github.com/hideyukiMORI/NeNeFlow/issues/206) で [PM-001・002](../SPECIFICATION.md) を設定。M1〜M5 の上に外部 BPMN の相互運用と作図・編集を記法ごとに広げ、[全範囲の受入](quality/process-modeling-206.md)を経て [#120 の提出確認](quality/store-readiness.md)へ進む。M6・M7 の翻訳は別に進捗を管理する。

| 節目 | 利用者ができること・完了条件 | 実装範囲 |
| --- | --- | --- |
| [M1 白紙から作成して保存・再開](https://github.com/hideyukiMORI/NeNeFlow/milestone/1) | 2ファイルを要求せず、新規の購買申請を作図・修正・取消できる。BPMN XML と DI を保存し、再起動後に開いて編集を続けられる。失敗時に原本と作業を失わない。 | ED-001、ED-002、ED-003、ED-004、ED-005 |
| [M2 既存図の編集と配布](https://github.com/hideyukiMORI/NeNeFlow/milestone/2) | 既存 BPMN の編集可否を判断し、扱えない内容を失わない。担当レーンと分岐を編集し、印刷・PDF で配布できる。 | ED-006、ED-007、ED-008 |
| [M3 現行版と改訂の管理](https://github.com/hideyukiMORI/NeNeFlow/milestone/3) | 業務一覧から現行版を特定できる。下書きの改訂、確定、旧版参照、復元を履歴を失わず行える。比較は任意。 | OP-001、OP-002 |
| [M4 担当と手順書の運用](https://github.com/hideyukiMORI/NeNeFlow/milestone/4) | 現行版の工程から担当・手順書に到達でき、参照切れや改訂時の要確認事項が分かる。 | OP-003 |
| [M5 見直しと保守](https://github.com/hideyukiMORI/NeNeFlow/milestone/5) | 改訂の影響を確認し、見直しを記録できる。業務図・版・関連情報をバックアップから復元できる。 | OP-004、OP-005 |
| [M6 作図・運用の6言語対応](https://github.com/hideyukiMORI/NeNeFlow/milestone/6) | 作図の多言語プレビューを導入。日本語を含む6言語で作成、編集、保存、再開、運用まで確認する。 | L10N-001、L10N-002 |
| [M7 表示言語を12言語へ拡張](https://github.com/hideyukiMORI/NeNeFlow/milestone/7) | 追加6言語で同じ操作・表示基準を満たす。[言語別の受入計画](LOCALIZATION.md) | L10N-003 |

M1 は2026-12-20に[購買申請の保存と再開](quality/gate-proofs.md#issue-72)を確認。M2 は [ED-006 外部図の取り込みと原本保護](quality/gate-proofs.md#issue-73)、[ED-007 担当レーン](quality/gate-proofs.md#issue-74)、[ED-008 印刷・PDF](quality/gate-proofs.md#issue-75) を完了。M3 は [OP-001 業務一覧と現行版・下書き](quality/gate-proofs.md#issue-76) と [OP-002 改訂の確定と旧版の復元](quality/gate-proofs.md#issue-77) を完了。M4 は [OP-003 担当と手順書](quality/gate-proofs.md#issue-78) を完了。M5 は [OP-004 業務の見直しと確認記録](quality/gate-proofs.md#issue-79) と [OP-005 バックアップと復元](quality/gate-proofs.md#issue-80) を完了。これで M1〜M5 の実装範囲を満たした。

## 実装の順序

```text
M1  #68 文書 → #69 編集履歴 ┬→ #70 単一キャンバス ┐
                             └→ #71 XML 往復 ─────┴→ #72 保存・再開
M2  #72 → #73 外部入力 → #74 レーン・整列 → #75 印刷・PDF
M3  #72 → #76 業務一覧 → #77 版の確定と復元
M4  #77 → #78 担当と資料
M5  #78 → #79 見直し → #80 バックアップと復元
M6  #112 作図プレビュー → #118 言語の保存・復元 → #114 作図・入出力 → #115 運用と6言語の受入
M7  #115 → #116 追加6言語の受入
```

矢印は技術上の前提。多言語化は M6、M7 と進める。M3 の版管理は M1 の保存単位を使い、印刷や比較に依存させない。M5 の一括復元を待たず、M1 から個別ファイルの保存失敗と取消を保護する。

## v1.0.0 以降の作図範囲

最初の課題は [#123 並列分岐・合流](https://github.com/hideyukiMORI/NeNeFlow/issues/123)（ED-009）。在庫確認と与信確認を並行して行い、両方を待って出荷する図を作成・保存・再開できることを確認する。残る記法と次の候補は [BPMN の対応範囲](BPMN_COVERAGE.md) に記載する。

次の [#124 ユーザータスクとサービスタスク](https://github.com/hideyukiMORI/NeNeFlow/issues/124)（ED-010）で、同じ図の中の担当者による承認と自動照会を区別する。[取込と保存の試験](quality/task-types-124.md)。

## 通して確認する例

- **M1**　白紙から購買申請を描く。条件を「100万円以上」から「50万円以上」に編集し、取消・やり直し後に保存。アプリを閉じて一つのファイルから再開し、別名保存した図を再編集する。元ファイル、式、経路、図形を照合する。
- **M2**　既存図を開き、担当レーン間で工程を移し、折れ点を直して印刷する。未対応の拡張を含む別の試料で破壊的な保存ができないことを確認する。
- **M3**　初版の確定後、下書き変更中も現行版を参照する。改訂を確定してから過去版を下書きへ戻し、履歴を照合する。
- **M4–M5**　改訂で参照先を失った資料を見つけ、担当者が修正・確認する。別の場所に復元し、現行版、関連、期限、確認記録を照合する。

## 作図の利用評価

M1〜M5 完了後、[経費精算の作図から再編集まで](quality/gate-proofs.md#issue-99)を通して確認し、接続先と経路を見ながらドラッグで接続できるようにした。BPMN の対応範囲と配布版の扱いは変更していない。

## 比較の位置付け

[既存の変更表](../README.md)は独立した読取専用ツールとして維持する。再採番候補の手動確定、確認メモ、比較表出力は将来候補。主機能の完了条件に混ぜない。比較の FR-001〜008 は引き続き比較境界に適用する。

[実装 TODO](todo/current.md) · [実装方法と設計パターン](IMPLEMENTATION.md) · [GitHub の進捗](https://github.com/hideyukiMORI/NeNeFlow/milestones)
