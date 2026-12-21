# 0048　作図要求の処理時に表示言語を渡す

受理　2026-12-21　#114　L10N-002　ARC-001 / ARC-004 / ARC-006 / ARC-010 / ARC-011

編集拒否やファイル処理の理由は flow_edit と flow_storage の閉じた結果型で返る。flow_app が表示する理由を選び、flow_view の DrawingMessage と XmlMessage から [既存の対訳表](0044-drawing-language.md) を参照する。日本語で返却した文を別の場所で照合しない。比較の XML 診断も同じ理由の対応表を利用し、比較の表示言語自体は #115 で扱う。

flow_view::run に渡す作図コールバックの引数を Language と Drawing にする。Editor で保持する言語を要求ごとに渡すので、保存の途中で言語を切り替えると完了時点の言語で案内される。言語を Workspace や非同期処理に保存しない。[印刷](0047-preview-language.md) も同じ引数を使い、Drawing::Print 内の言語指定は廃止する。print_preview には従来どおり作成時点の言語を渡す。起動前の診断は初期言語の日本語を使う。
