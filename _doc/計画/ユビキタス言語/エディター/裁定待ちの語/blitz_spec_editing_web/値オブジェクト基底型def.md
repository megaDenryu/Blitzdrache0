# 裁定待ちの語(エディター・blitz_spec_editing_web/値オブジェクト基底型def)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: 2026-10-28 第4段の U1〜U5

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| 値オブジェクト基底型 | エディター | 値オブジェクト基底型とは、仕様シートが定義する独自型が土台に取る組み込みの型の区別の、通信の形のことである。JSONの文字列(`string`・`number`・`boolean`・`enum`)と1対1に対応する。 | `crates/blitz_spec_editing_web/src/値オブジェクト基底型def.rs` | 移植元(GameScriptingTheory)の `crates/editor_server/src/spec_repository/raw_data.rs` の型の名前と同じ語。ブラウザの編集モデルを移植元から移すため、名前を変えられない | x | 変えない |
