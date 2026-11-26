# 裁定待ちの語(エディター・blitz_editor_core/自動保存errorlistdef)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。

## 出典の節: 2026-11-25 テクスチャと材質(#344)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| 自動保存ErrorList | エディター | 自動保存ErrorListとは、自動保存のファイルを書けなかったか消せなかった失敗を、起きた順に並べたもののことである。失敗が無ければ空である | `crates/blitz_editor_core/src/自動保存errorlistdef.rs`・`crates/blitz_editor_core/src/型を消したファイルdef.rs`・`crates/blitz_editor_web_core/src/要求を受けた結果def.rs` | 書き手のスレッドがまだ返していない失敗と今の操作の失敗を、層3は失敗をログへ書かず、全部まとめて層6へ返す。1件の `Option<自動保存Error>` では2件目以降が消える | x |  |
