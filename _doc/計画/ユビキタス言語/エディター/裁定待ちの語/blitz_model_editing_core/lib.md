# 裁定待ちの語(エディター・blitz_model_editing_core/lib)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。

## 出典の節: 2026-11-17 モデル編集の第1段の形の計算(検収の直し)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| blitz_model_editing_core(クレート名) | エディター | blitz_model_editing_core とは、モデル編集の道具のうち、画面を持たない側(ネイティブ版エディターの層5のコア)のクレートの名前のことである | `crates/blitz_model_editing_core/Cargo.toml`・`crates/blitz_model_editing_core/src/lib.rs` | 道具ごとのコアの名前は、道具の名前と `editing_core` の組(`blitz_chunk_editing_core`・`blitz_timeline_editing_core`)で付けてあり、それに当てて作った。道具の名前「モデル編集」の `model` は、下の行の種類の名前「モデル」に合わせた。クレート名は裁定待ちである | o |  |
