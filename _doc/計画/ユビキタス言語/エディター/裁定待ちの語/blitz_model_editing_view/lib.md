# 裁定待ちの語(エディター・blitz_model_editing_view/lib)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: 2026-11-17 モデル編集の第1段 任務C(単位C2。形の層の一覧のパネル。`_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断C2とC3)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| blitz_model_editing_view(クレート名) | エディター | blitz_model_editing_view とは、モデル編集の道具のうち、画面を持つ側(ネイティブ版エディターの層5の道具の画面)のクレートの名前のことである。モデル編集の道具のコア(blitz_model_editing_core)の編集ファイルを映し、利用者の操作をコアのコマンドにして返す | `crates/blitz_model_editing_view/src/lib.rs`・`crates/blitz_model_editing_view/Cargo.toml` | 道具の画面の名前は、道具の名前と `editing_view` の組(`blitz_chunk_editing_view`・`blitz_timeline_editing_view`)で付けてあり、それに当てて作った。コアの名前 `blitz_model_editing_core` と対にした。クレート名は裁定待ちである | x | 変えない |
