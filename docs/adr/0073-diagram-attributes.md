# ADR 0073　図面の名前・説明・解像度を作図内容と分ける

受理　2026-12-21　#146　ED-032

#146 は単一の BPMNDiagram の name、documentation、resolution を図面の情報として保持する。definitions・process・documentation 要素とは独立で、画面の拡大率や印刷寸法に使わない。DI.xsd の文字列と double のうち、解像度は有限で正の値に限定し、元の属性値の表記を保つ。空の名称・説明と省略を区別する。図面が複数ある場合や未知属性は引き続き保護し、既存の図面 ID の正規化を維持する。依存・スキーマ変更なし。
