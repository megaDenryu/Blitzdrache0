# 裁定待ちの語(開発基盤・blitz_log/ログのwriteerrordef)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| ログのwriteError | 開発基盤 | ログのwriteErrorとは、保存先・名前・時計・入出力・起動種類の再設定の失敗を区別して保持する型付きエラーのことである。 | `crates/blitz_log/src/ログのwriteerrordef.rs` | blitz_fileのエラーだけでは、ログの起動と保存の失敗をまとめて伝えられないため。 | x | 変えない |
