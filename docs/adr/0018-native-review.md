# 0018 Windows 試用画面を flow_view に置く

受理 2026-12-20 / #35 / ARC-002、005、006、011 / RS-009 / CNF-009、010

変更表をローカルで確認するため flow_app の main が flow_view::run に Intent を受け取る関数を渡す。入力変更時は実行と確認を取り消す。表示結果はワーカーから一度だけ転送する。比較、ファイル読取、時刻取得を画面に持たせない。

Win32 の標準コントロールと IFileOpenDialog は winsafe 0.0.29（MIT、gui / shell、外部依存なし）の安全な公開 API に限定する。生の FFI を本体に持ち込まず、追加ランタイムを配らずに済む。外部ライブラリ内の unsafe と Unicode 変換は更新時に再確認する。図の Direct2D 描画と配布は別途扱う。
