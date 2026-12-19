# 0022 図の番号と変更表を同じ列で採番する

受理 2026-12-20 / #51 / FR-005、006、007 / ARC-002、005

flow_view が flow_review の読み取り専用の変更列を使う。LayoutVisibility の定義を flow_review に移し、flow_view は再公開する。ReviewReport::visible_changes の順序から図と変更表を同じ番号で示す。1要素の複数の変更は連続しているので範囲で示す。旧新で種別が変わり同一 ID が別行になる場合を区別する。画面内で表示用の文字列から ID や番号を復元しない。
