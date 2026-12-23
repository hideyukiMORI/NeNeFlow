# ADR 0188　タスク内プロパティの編集と受渡方向

受理　2026-12-23　[#406](https://github.com/hideyukiMORI/NeNeFlow/issues/406)　ED-136　親 #361

[OMG BPMN 2.0.2 §10.4.1](https://www.omg.org/spec/BPMN/2.0.2/PDF#page=238) の Property を既存の DataProperty で扱う。タスクが所有するデータとして宣言し、図形を新設しない。[ADR 0181](0181-task-parameters.md) の通常・ユーザー・手動タスクに Edit::AddProperty で Property_n を採番する。入出力仕様や集合を作らず宣言の末尾に加える。

名称・状態名・削除は Edit::ChangeParameter を使い、タスク内の一意な ID から項目の種類を検査する。property への集合指定と関連が残る削除を拒否する。最後の宣言を除いたら所有者の空の一覧も除く。[ADR 0182](0182-data-associations.md)・[0187](0187-data-link-routing.md) の接続と付け替えは同じタスクの property も候補にできる。関連ごとに方向を明示し、接続済みの表示も方向別にする。画面は F7 内でプロパティと入出力を切り替える。

同一タスクの比較では FlowReview::Property の旧・新を個別に省略可能にし、片側だけの ID も報告する。再採番を改名と推定しない。読取専用の解析で項目を取得できなかった可能性がある場合は片側の欠落を確定しない。宣言順だけの差異は従来どおり報告しない。保存形式と依存関係は維持する。
