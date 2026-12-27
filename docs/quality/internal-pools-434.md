# 内部プールの通信図を白紙から作成する

2026-12-27　Windows　[#434](https://github.com/hideyukiMORI/NeNeFlow/issues/434)　ED-093〜096・149　[ADR 0201](../adr/0201-internal-pools.md)

## 操作と結果

1. 白紙で H の[5番目の候補](../design/InternalPoolPicker-434.png)を確定。依頼元と受付先がそれぞれ別の空プロセスを参照し、メッセージフロー1本で結ばれた。1回の取消で白紙に戻り、やり直しで元の図と一致した。
2. 8 で配送担当を追加し、接続操作で受付先から配送担当へ結んだ。線に「注文内容」「出荷依頼」と入力した。[保存した図](../design/InternalPools-434.bpmn)を開き直して編集時のモデルと一致した。
3. 編集画面の入力処理と Direct2D のメモリ描画で、[1180×720 の全体表示](../design/InternalPools-434.png)、680×420、960×640 の150%描画を確認した。印刷 HTML に3参加者と2本の線の名前が含まれた。物理キー・マウスでの通し操作と紙への出力は未検証。

## 保存と互換性

- 最初の2参加者、3画面条件の保存結果、配送担当を発送部に改名した図の計5件を bpmn-moddle で読み込み、警告は0件。各参加者の processRef、非実行指定、線の向き、平面の参照を照合した。外部再保存の前後10ファイルが BPMN20.xsd に適合した。
- 外部再保存後の5件を Flow で読み、同一由来として比較した対象に差分なし。すべてで参加者と通信線を追加し、線の追加を取り消せた。改名前後の比較は名称の変更1件。元ファイルのバイト列に変更なし。
- 台帳の現行版を改訂し、旧版を下書きに復元。バックアップから別の台帳に復旧し、再読込後の項目と台帳ファイルのバイト列が一致した。

## 自動検証

- `cargo test --locked -p flow_edit -p flow_storage -p flow_view --lib -- internal_pool pool_communication event_picker partner_tasks message_pool`
- `cargo test --locked -p flow_edit --lib -- internal_pools`
- `cargo clippy --locked -p flow_storage -p flow_domain -p flow_view -p flow_edit --all-targets -- -D warnings`

初回のテストで不足していた型の参照を修正した。複雑度の指摘を受けてショートカット表示の判断を分離し、履歴のテストを目的別に分けた。上記検査は成功。自己接続、既存図の置換、既存 ID の再利用を拒否し、通常図では外部プールを配置できる。

## 残る範囲

工程のある既存の協調図は従来の編集制限を維持する。内部プロセス内の工程・レーンの新規作図、参加者と通信線の削除、内部と外部の混在は今回の対象外。[PM-001・002](process-modeling-206.md) は継続。
