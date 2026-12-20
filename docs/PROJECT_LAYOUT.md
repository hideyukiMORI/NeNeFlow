# モジュール構成と依存規則 — NeNe Flow

> Status: normative（規範）/ 2026-12-19 初版
> パッケージルート: `flow`

モジュールグラフはアーキテクチャの一部である。**パッケージの命名規約だけでは依存の境界にならない。**
承認された一覧の機械可読な正本は `eng/architecture.json` で、規約検査がそれと実際のビルドグラフを突き合わせる（ARC-002）。

---

## 1. 承認されたモジュール

実体は flow_domain、flow_edit（ADR 0025 / 0026）、flow_review、flow_storage（ADR 0003 / 0004 / 0016 / 0028 / 0029 / 0030、flow_domain・flow_review を参照し外部依存は xml と設定用の winsafe）。flow_app は編集セッション、ワーカーと flow_view を合成する（ADR 0017、0018）。flow_win32 は見直し基準日を取得する（ADR 0037）。



```text
flow_app
    合成ルート。ポートに実装を結び、UI を起動する。端末出力と終了コードを持つ唯一の場所

flow_view
    画面。状態を描き、意図を発行する

flow_win32
    現在時刻・乱数・環境を読める唯一のモジュール

flow_storage
    永続化に触れる唯一のモジュール

flow_edit
    編集中の文書、操作の確定と履歴

flow_review
    ポートの宣言、表示値の生成、結果型

flow_domain
    値・不変条件・閉じた選択肢。標準ライブラリ以外に依存しない
```

---

## 2. 許可された依存グラフ

```text
flow_domain
    -> 標準ライブラリのみ

flow_edit / flow_review
    -> flow_domain

flow_win32
    -> flow_domain, winsafe（kernel、ローカル暦日）

flow_storage
    -> flow_review, flow_domain, xml, winsafe（advapi、利用者別の配色のみ）

flow_view
    -> flow_domain（図形）、flow_review（表示順）、winsafe（gui、shell、dwm で窓、入力、タイトルバーの配色）、mltg（Direct2D と DirectWrite）、accesskit と accesskit_windows（支援技術）

flow_app
    -> flow_edit, flow_review, flow_storage, flow_view, flow_win32（ADR 0027 / 0037）
```

ここに無い依存はすべて禁止である。とくに:

- core -> UI 枠組み: **禁止**（標準ライブラリ同梱ならビルドグラフでは塞げないので検査層で塞ぐ）
- domain -> application: 禁止
- application -> アダプタ: 禁止
- ui -> アダプタ: 禁止
- アダプタ -> 別のアダプタ: 禁止
- 何か -> 合成ルート: 禁止

---

## 3. 各モジュールの責務

### `flow_domain`

意味の正本を持つ。値型・閉じた選択肢・不変の設定値・拒否理由と結果型。
UI 状態・直列化注釈・永続化・現在時刻を持たない。**production 依存の追加そのものをビルドが拒否する**（ARC-003）。

### `flow_edit`

新規文書の作成と編集操作を扱う。flow_domain の Process と最大32操作の履歴を保持し、編集・取消・やり直しで次のセッションを返す。ファイル、描画、比較要求には依存しない。

### `flow_review`

振る舞いの調整を持つ。ポート・表示値の生成・結果型。UI 枠組み・永続化・ファイル・ネットワークを知らない。



### `flow_win32`

時刻ポートの実装をただ 1 つ持つ。🔑 **決定性の禁止を適用しない唯一のモジュール**であり、その差分はビルド設定に明示的に書かれている（ARC-007）。

### `flow_storage`

永続化ポートの実装。保存形式の版と移行（ARC-009）。DTO はここに閉じる。編集用の read_bpmn と write_bpmn は比較と同じ XML 境界を使う（ADR 0028）。DocumentFile が一時ファイルと原本の照合、置換を担う（ADR 0029）。

### `flow_view`

application が作った値を描き、操作を意図として渡す（ARC-011）。可変性の隔離区画（ARC-005）。

### `flow_app`

依存を結ぶ。端末出力と終了コードを扱ってよい唯一の場所（ARC-006）。

---

## 4. ソースの置き場



| 種類 | 置き場 |
| --- | --- |
| production | crates/*/src |
| テスト | crates/*/tests（テストソースは規約検査の対象外だが、決定性の禁止は適用する） |
| 検査設定 | clippy.toml（置いた設定が読み込まれていることを CNF-007 が見る） |
| 生成コード | なし（生成マーカー付き・手で編集しない・再現可能） |
