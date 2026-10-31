# 裁定待ちの語(描画・blitz_running_world/動いている世界def)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。

## 出典の節: 2026-11-01 試遊の共有の契約の U1(描画束の区画。`_doc/設計/試遊の共有の契約の実装の設計.md` の3.1)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 |
|---|---|---|---|---|
| 描画束の区画(動いている世界・ストリーミング配線・描画束の出し入れ・描画束の往復の材料・公開済みの世界の組の反映先のフィールドと、`try_起動する`の引数の名前) | 描画 | 動いている世界の描画束の区画とは、ウインドウを持つ側が開いて番号だけを渡した、動いている世界が起動時シーン・遠景・チャンクの描画束を足して外し、実破棄を引き取る区画のことである | `crates/blitz_running_world/src/動いている世界def.rs`・`crates/blitz_running_world/src/動いている世界def/起動.rs`・`crates/blitz_running_world/src/streaming.rs`・`crates/blitz_running_world/src/draw_bundle_ledger/描画束の出し入れdef.rs` | blitz_render の語「描画束の区画」を使う場所である。語そのものの定義は `描画/裁定待ちの語/blitz_render/draw_bundle_id.md` にある |
