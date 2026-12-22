# ADR 0105　呼出アクティビティの種類と内訳図の有無を識別する

受理　2026-12-21　#178　ED-064

[OMG BPMN 2.0.2 §10.3.6](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=212) と [MIWG B.1.0](https://github.com/bpmn-miwg/bpmn-miwg-test-suite/blob/4d7d9ffd33387613bf865d791c84c0c67ced03a3/Reference/B.1.0.bpmn) を参照。callActivity は独自の種類で表し、文書内の process、globalTask、globalUserTask を宣言順によらず結び付ける。太枠で区別し、呼出先の種類に応じて折りたたみ記号・ユーザータスク記号を付す。実行と編集は許可しない。

複数プロセスの閲覧では、折りたたみの呼出先で参加者でも展開対象でもなく、全工程・全順序フローが図示されていないプロセスに限り、内部参照の検証後に未配置のまま保持できる。外部とのメッセージ接続や一部の配置がある場合は欠落を許さない。通常の工程や展開した呼出先には既存の図形検査を適用する。
