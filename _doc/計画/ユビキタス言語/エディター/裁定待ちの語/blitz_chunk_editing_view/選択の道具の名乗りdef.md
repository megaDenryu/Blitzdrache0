# 裁定待ちの語(エディター・blitz_chunk_editing_view/選択の道具の名乗りdef)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: 編集の入力の道具の層とパネルの層(判断21。PR #245)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| 選択の名乗り・造成の名乗り・地表ペイントの名乗り・道作成の名乗り・道編集の名乗り・建物の名乗り・等高線の名乗り・粗マスの名乗り(定数の名前) | エディター | 〜の名乗りとは、チャンク編集の各道具の道具の名乗りの定数のことである | `crates/blitz_chunk_editing_view/src/選択の道具の名乗りdef.rs`・`crates/blitz_chunk_editing_view/src/筆の道具の名乗りdef.rs`・`crates/blitz_chunk_editing_view/src/道路の編集/道路の道具の名乗りdef.rs`・`crates/blitz_chunk_editing_view/src/建物と散布/建物の道具の名乗りdef.rs`・`crates/blitz_chunk_editing_view/src/見下ろし図の編集/見下ろし図の道具の名乗りdef.rs` | 編集モードの列挙の選択肢と操作の案内文の対応を、道具ごとのモジュールの定数へ移した | x | 変えない |
