# 裁定待ちの語(ゲーム実行・blitz_assembly/ベイ格子def)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: ゲーム実行

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 |
|---|---|---|---|---|
| 置く(升目を置く) | ゲーム実行 | 置くとは、建物の格子へ升目を座標を指して1つ入れる操作のことである。同じ座標へ2度置くのを拒む | `crates/blitz_assembly/src/ベイ格子def/升目の表.rs:28`、`crates/blitz_assembly/src/ベイ格子def/ベイ格子の組み手def.rs:31`(升目を1つ置く) | 操作の言葉の表に「置く」に当たる語が無い |
| 据える(部品を据える) | ゲーム実行 | 据えるとは、展開の途中の部品を配置表の1件として固定する操作のことである | `crates/blitz_assembly/src/ベイ格子def/recipe_conversion.rs:65`(骨格を据える)、`crates/blitz_assembly/src/expansion/据えた部品def.rs:50`(部品を1件据える) | 操作の言葉の表に「据える」に当たる語が無い。「据えた部品の番号」という型名にも使っている |
| 足す(手順や配置の末尾へ足す) | ゲーム実行 | 足すとは、組み立ての途中の並びや表の末尾へ、1件を加える操作のことである | `crates/blitz_assembly/src/ベイ格子def/升目をつなぐ木def.rs:50`(張った升目の隣を順に足す)、`crates/blitz_assembly/src/ベイ格子def/升目をつなぐ木def.rs:61`(隣を1つ足す)、`crates/blitz_assembly/src/expansion/部品ごとの配置def.rs:25`・`crates/blitz_assembly/src/expansion/部品ごとの配置表.rs:43`(配置を1件足す)、`crates/blitz_assembly/src/expansion/手順の組み手def.rs:51`(壁面の飾りを足す)、`crates/blitz_assembly/src/expansion/木の手順の組み手def.rs:39`(節へ枝と葉房を足す) | 操作の言葉の表に「足す」に当たる語が無い。点の演算の「足す」とは別の意味で、1語1義が破れる |
| 積む(指示や部品の並びへ積む) | ゲーム実行 | 積むとは、組み立ての指示や部品の定義の並びへ、1件を順に加える操作のことである | `crates/blitz_assembly/src/ベイ格子def/据わった骨格へ壁と飾りを積む係def.rs:43`(壁の外面へ飾りを積む)、`crates/blitz_assembly/src/expansion/手順の組み手def.rs:39`(階を積む)、`crates/blitz_assembly/src/expansion/指示の並びの組み手def.rs:22`(接合を1つ積む)、`crates/blitz_assembly/src/part/部品カタログ組み立て器def.rs:26`(部品を1つ積む。同じ識別子の部品を2件積むことを拒む) | 操作の言葉の表に「積む」に当たる語が無い。描画の「命令を積む」と同じ表記で、別の区切られたドメインの意味と重なる |
| 組む・組み上げる(升目や部品カタログの名前) | ゲーム実行 | 組む・組み上げるとは、升目を1つ組む操作と、部品カタログの積み上げを閉じて不足を全件集める操作のことである | `crates/blitz_assembly/src/ベイ格子def/recipe_conversion.rs:45`(升目を1つ組む)、`crates/blitz_assembly/src/part/部品カタログ組み立て器def.rs:35`(組み上げる) | 操作の言葉の表に当たる語が無い。ビルダーを完成させる操作の名前(閉じる・組み上げる)の言い方も揃っていない |
| 定める(部品の識別子を預ける) | ゲーム実行 | 部品を1つ定めるとは、骨格方式の役割へ部品の識別子を預ける操作のことである。同じ役割へ2度預けると後の識別子が残る | `crates/blitz_assembly/src/ベイ格子def/骨格方式の役割ごとの部品の識別子の組み手def.rs:27`(部品を1つ定める) | 操作の言葉の表に当たる語が無い |
