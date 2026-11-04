# 裁定待ちの語(エディター・blitz_timeline_editing_view/lib)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: 2026-11-05 タイムラインのパネル

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 |
|---|---|---|---|---|
| タイムライン編集の道具の画面(クレート名 blitz_timeline_editing_view) | エディター | タイムライン編集の道具の画面とは、ネイティブ版エディターの層5のうち、タイムラインの道具のコア(blitz_timeline_editing_core)の編集ファイルを映し、利用者の操作をコアのコマンドにして返す、画面を持つ側のクレートのことである | `crates/blitz_timeline_editing_view/src/lib.rs・crates/blitz_timeline_editing_view/Cargo.toml` | 物語編集・チャンク編集の道具の画面(blitz_chunk_editing_view)と同じ層に、タイムラインの道具の画面を置くためのクレート名が要った。層の名前は設計正本の「層と持ち主」の表にある |
