# 0046　外部図の案内は表示するときに翻訳する

受理　2026-12-21　#114　L10N-002　ARC-001 / ARC-004 / ARC-006 / ARC-011

[ADR 0031](0031-external-bpmn.md) の取込判定は flow_storage が行う。flow_app は DocumentAccess を、案内なし、別名保存の案内、読取専用の理由別の案内に投影する。flow_view の Sheet::with_external_notice は固定文字列に代わり Option<ExternalNotice> を受け取る。この値は表示用であり、編集・保存の可否の判定には使わない。

開いた後も [ADR 0044](0044-drawing-language.md) の Editor が現在の CanvasText を使い、ステータスバーと UI Automation の説明を同時に更新する。翻訳済みの文字列を逆引きしたり、言語変更時に外部ファイルを再読込したりしない。依存方向と保存形式は維持する。
