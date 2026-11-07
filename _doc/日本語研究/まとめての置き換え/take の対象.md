# take の対象

この文書は、名前が「〜を取り出す」で終わり、持っている値を渡して自分の手元を空にする関数とメソッドの名前を、規約の操作の言葉の `take〜` へまとめて置き換えた回の、対象の一覧と前と後の名前の一覧である。決まりは `.claude/GlobalAI/rules/命名.md` の「操作の言葉」の表と、その下の項にある。

## 名前の決め方

- `take` の後ろに、何を渡すかの名詞を日本語で直接続ける(`取り消す項目を取り出す` → `take取り消す項目`)。後ろが英字で始まるときだけ `_` を挟む(`入力を取り出す` → `take_eguiの入力`)
- `Result` を返すものは `try_take〜` にする
- 対象に入れるのは、本体が自分の持つ値を `Option::take`・`mem::take`・`mem::replace`・`take_if`・`extract_if` で抜くか、自分の並びから `pop`・`pop_front`・`pop_back`・`remove`・`swap_remove` で抜いて渡すものである。並びから1つを抜いて渡すもの(積んだノードの位置の山・辿る状態の待ち行列・操作の履歴)も、渡したものが手元に残らないので入れた
- 今の名前の名詞が「何の」を言えていないもの(`取り出す`・`結果を取り出す`・`入力を取り出す` など)は、本体が渡す値の型から名詞を取る

## 対象

対象は、`crates/` と `xtask/` の Rust のコードで、名前が「取り出す」で終わる関数とメソッドである。始めの時点で 122 件あり、そのうち 21 件を置き換え、101 件を外した。外したものの多くは、文書・報告・引数の並びの中から値を抜き出すだけで元を残すものと、`self` を使い切って中身を返すものである。置き換えたものは、`blitz_app` 1 件・`blitz_collision` 2 件・`blitz_design_verification` 1 件・`blitz_display` 1 件・`blitz_editor` 3 件・`blitz_editor_core` 3 件・`blitz_engine` 2 件・`blitz_render` 4 件・`blitz_sim` 4 件にある。

`editor_web` の TypeScript と `assets/` の Python にも、名前が「取り出す」で終わる関数がある(約 29 件)。この回の対象の外である。

## 対象から外したもの

- self を値で受けて使い切り、中身を返す。手元が残らないので take〜 でなく into〜 に当たる(14 件)
  - `台帳を取り出す`(`crates/blitz_asset_compiler/src/実行時形式へのコンパイル/建物外形カタログdef/差し替えの候補def.rs:27`)
  - `覚えている候補を取り出す`(`crates/blitz_collision/src/solver/smallest.rs:39`)
  - `覚えている軸を取り出す`(`crates/blitz_collision/src/接触点集合/最小の貫通の軸def.rs:73`)
  - `次の状態を取り出す`(`crates/blitz_design/src/問い合わせを伴う関数.rs:45`)
  - `次の状態を取り出す`(`crates/blitz_design/src/状態遷移関数/成功結果.rs:35`)
  - `失敗の理由を取り出す`(`crates/blitz_design/src/状態遷移関数.rs:46`)
  - `グラフを取り出す`(`crates/blitz_design_verification/src/設計関係グラフdef.rs:71`)
  - `資源を取り出す`(`crates/blitz_render/src/vulkan/材質資源表/generation.rs:86`)
  - `取り出す`(`crates/blitz_sim/src/剛体の状態と作用/作用の蓄積器.rs:57`)
  - `画像を取り出す`(`xtask/src/acceptance/描画検収の実行環境def/検収の1回の実行def.rs:34`)
  - `構文を取り出す`(`xtask/src/conform/設計オントロジーの規約検査/実装の見出しdef.rs:28`)
  - `取り出す`(`xtask/src/アセット生成器/arguments/語listdef.rs:38`)
  - `標準エラーの全文を取り出す`(`xtask/src/インストーラーの組み立て/ライセンス表示の生成の警告def.rs:42`)
  - `try_提示劣化一覧として取り出す`(`crates/blitz_render/src/vulkan/frame/送信後の結末def.rs:18`)
- 引数の値を使い切って中身を返すだけの自由関数(試験の答えから接触や当たりを抜く、生成の結果を開くなど)。持ち主の手元を空にしない(11 件)
  - `try_群を持たない束のプリミティブ描画項目を取り出す`(`crates/blitz_chunk_editing_view/src/地形の表示def/描画束の登録先def.rs:97`)
  - `接触を取り出す`(`crates/blitz_collision/src/テストツール/カプセルの掃引test準備.rs:28`)
  - `線分の当たりを取り出す`(`crates/blitz_collision/src/テストツール/三角形の線分の問い合わせtest準備.rs:34`)
  - `接触を取り出す`(`crates/blitz_collision/src/テストツール/動く形の対test準備.rs:33`)
  - `当たりを取り出す`(`crates/blitz_collision/src/テストツール/回転済みの直方体への線分test準備.rs:16`)
  - `接触を取り出す`(`crates/blitz_collision/src/テストツール/直方体の詳細判定の掃引test準備.rs:22`)
  - `接触を取り出す`(`crates/blitz_collision/src/テストツール/高さ場のカプセルの掃引の問い合わせtest準備.rs:81`)
  - `当たりを取り出す`(`crates/blitz_collision/src/テストツール/高さ場の線分の問い合わせtest準備.rs:102`)
  - `当たりを取り出す`(`crates/blitz_engine/src/テストツール/高さ場の問い合わせtest準備.rs:19`)
  - `接触を取り出す`(`crates/blitz_engine/src/テストツール/高さ場の問い合わせtest準備.rs:30`)
  - `補正を取り出す`(`crates/blitz_sim/src/contact/非貫通/補正tests.rs:24`)
- Result を開いて中身を返す(不変条件が破れたら止めるか、失敗をエラーへ変える)。手元を空にしない(11 件)
  - `不変条件を確認して取り出す`(`crates/blitz_appearance/src/時間帯と大気/空入力の組み立て.rs:32`)
  - `升目の破れを取り出す`(`crates/blitz_asset_compiler/src/テストツール/仕様/建物の格子ソースの棄却.rs:15`)
  - `定数の検証結果から値を取り出す`(`crates/blitz_engine/src/lighting.rs:62`)
  - `クラスタ多光源の検証結果から値を取り出す`(`crates/blitz_engine/src/lighting.rs:66`)
  - `定数の検証結果から値を取り出す`(`crates/blitz_engine/src/フレーム構成.rs:31`)
  - `升目の値を取り出す`(`crates/blitz_engine/src/高さ場/高さ場の地表の面の問い合わせ.rs:75`)
  - `検査用の固定値から作った値を取り出す`(`crates/blitz_render/src/テストツール/クラスタ多光源test準備.rs:28`)
  - `検査用の固定値から作った値を取り出す`(`crates/blitz_render/src/テストツール/法則/原点不変test準備.rs:26`)
  - `try_パイプラインを取り出す`(`crates/blitz_render/src/vulkan/pipeline/グラフィックスパイプライン/finish.rs:8`)
  - `try_パイプラインを取り出す`(`crates/blitz_render/src/vulkan/pipeline/シャドウパイプラインdef/finish.rs:8`)
  - `try_生成結果から取り出す`(`crates/blitz_render/src/vulkan/全画面パスのパイプライン.rs:77`)
- gltf の文書・プリミティブの中から抜き出す。元の文書は残る(12 件)
  - `try_ジョイントチャンネル一覧を取り出す`(`crates/blitz_asset_compiler/src/loader/animation/チャンネルの群.rs:11`)
  - `try_アニメーション一覧を取り出す`(`crates/blitz_asset_compiler/src/loader/animation.rs:21`)
  - `try_gltfから取り出す`(`crates/blitz_asset_compiler/src/loader/archetype.rs:40`)
  - `try_接合点の宣言の並びを取り出す`(`crates/blitz_asset_compiler/src/loader/joint/ノードの追加情報の走査.rs:15`)
  - `try_マテリアルを取り出す`(`crates/blitz_asset_compiler/src/loader/material.rs:18`)
  - `try_情報から取り出す`(`crates/blitz_asset_compiler/src/loader/material.rs:42`)
  - `try_法線情報から取り出す`(`crates/blitz_asset_compiler/src/loader/material.rs:55`)
  - `try_プリミティブから取り出す`(`crates/blitz_asset_compiler/src/loader/mesh/primitive.rs:26`)
  - `try_プリミティブのスキン属性を取り出す`(`crates/blitz_asset_compiler/src/loader/mesh/スキンの頂点.rs:10`)
  - `try_メッシュデータを取り出す`(`crates/blitz_asset_compiler/src/loader/mesh.rs:31`)
  - `try_スキンを取り出す`(`crates/blitz_asset_compiler/src/loader/skin.rs:26`)
  - `try_画像バイト列を取り出す`(`crates/blitz_asset_compiler/src/loader/テクスチャの復号.rs:24`)
- 引数の並び・文字列・終了時の報告の中から抜き出す。元は残り、parse〜 に当たる(33 件)
  - `try_引数一覧からテクスチャ格納の方式の指定を取り出す`(`crates/blitz_asset_compiler/examples/アセットのコンパイル/テクスチャ格納の方式の引数.rs:19`)
  - `引数一覧から取り出す`(`crates/blitz_asset_compiler/src/loader/contract/検査する契約def.rs:28`)
  - `引数一覧から取り出す`(`crates/blitz_asset_compiler/src/散布の焼き方def.rs:26`)
  - `引数一覧から取り出す`(`crates/blitz_asset_compiler/src/遠景地形の焼き方def.rs:27`)
  - `try_建物定義の識別子を引数から取り出す`(`crates/editor_server/src/bin/bake_one_building.rs:44`)
  - `try_語を取り出す`(`xtask/src/acceptance/報告の行def/キーに結ばれた値.rs:54`)
  - `クレート名を取り出す`(`xtask/src/conform/cargo設定ファイルの解析.rs:9`)
  - `依存名一覧を取り出す`(`xtask/src/conform/cargo設定ファイルの解析.rs:39`)
  - `try_名前と依存を取り出す`(`xtask/src/conform/クレート依存の一覧def/宣言の解析.rs:6`)
  - `番号を取り出す`(`xtask/src/conform/シェーダーの束縛/正本の束縛番号.rs:19`)
  - `見出し名を取り出す`(`xtask/src/conform/ドキュメントの節.rs:39`)
  - `try_取り出す`(`xtask/src/ow4_bench/gpu時間の表.rs:26`)
  - `try_cpu区間を取り出す`(`xtask/src/ow4_bench/measure.rs:32`)
  - `try_世界メートル毎テクセルを取り出す`(`xtask/src/ow4_bench/measure.rs:51`)
  - `try_vulkan確保を取り出す`(`xtask/src/ow4_bench/measure.rs:56`)
  - `try_標本を取り出す`(`xtask/src/xpbdソルバーの計測/parse.rs:24`)
  - `try_取り出す`(`xtask/src/ストリーミングの報告.rs:45`)
  - `事象列を取り出す`(`xtask/src/ストリーミングの計測/事象の順序.rs:41`)
  - `数字だけの版を取り出す`(`xtask/src/テストツール/契約/インストーラーの組み立て.rs:6`)
  - `match式のコマンド名を取り出す`(`xtask/src/テストツール/契約/コマンドカタログ.rs:30`)
  - `try_取り出す`(`xtask/src/動きベクトル/observation.rs:28`)
  - `try_終了時報告から計数報告を取り出す`(`xtask/src/報告の解析/extract.rs:8`)
  - `try_行一覧を取り出す`(`xtask/src/多光源クラスタ/assignment.rs:28`)
  - `try_割り当ての統計を取り出す`(`xtask/src/多光源クラスタ/assignment.rs:36`)
  - `try_区間の中央値を取り出す`(`xtask/src/多光源クラスタ/gpu時間.rs:31`)
  - `try_報告を取り出す`(`xtask/src/大気のベイク済み画像/parse.rs:32`)
  - `try_形の行を取り出す`(`xtask/src/局所可視度/parse.rs:43`)
  - `try_建物定義の識別子を引数から取り出す`(`xtask/src/建物を焼く.rs:61`)
  - `try_取り出す`(`xtask/src/時間再構成/observation.rs:30`)
  - `try_報告を取り出す`(`xtask/src/派生した環境/parse.rs:26`)
  - `try_点光源の影の計器を取り出す`(`xtask/src/点光源の影/instrument.rs:30`)
  - `try_報告を取り出す`(`xtask/src/遠方環境/parse.rs:49`)
  - `try_板の行を取り出す`(`xtask/src/間接照明の探針/parse.rs:31`)
- ビット列・値の一部を抜き出す計算(3 件)
  - `量子化段を取り出す`(`crates/blitz_asset_compiler/src/テストツール/bc1の参照の復号器test準備.rs:40`)
  - `ビット列の下位16ビットを取り出す`(`crates/blitz_collision/src/shape/外向きに丸めて狭める.rs:73`)
  - `ビット列の下位32ビットを取り出す`(`crates/blitz_collision/src/shape/外向きに丸めて狭める.rs:78`)
- 中を読むか探すだけで、手元を空にしない(9 件)
  - `金属粗さpbrを取り出す`(`crates/blitz_asset_compiler/src/テストツール/複数材質test準備.rs:66`)
  - `範囲を取り出す`(`crates/blitz_display/src/テストツール/仕様/uiを描いた範囲.rs:39`)
  - `登録の識別子を取り出す`(`crates/blitz_display/src/テストツール/仕様/テクスチャの更新.rs:9`)
  - `退避一覧を取り出す`(`crates/blitz_engine/src/テストツール/ストリーミング調停の動かし方test準備.rs:70`)
  - `優先度退避を取り出す`(`crates/blitz_engine/src/テストツール/仕様/ストリーミングの優先度による場所空け.rs:8`)
  - `範囲を取り出す`(`crates/blitz_render/src/vulkan/graph/パスの名前listdef.rs:17`)
  - `定まった解を取り出す`(`crates/blitz_sim/src/contact/normal_tangential_system/相補条件を満たす有効集合を探した結末def.rs:31`)
  - `集合を取り出す`(`crates/blitz_sim/src/contact/衝突の問い合わせの基準原点def/静的世界tests.rs:33`)
  - `段別メッシュを取り出す`(`crates/blitz_terrain_bake/src/テストツール/地形test準備.rs:49`)
- 走査を進めて次を返す(イテレーターの next に当たる)。借りた並びの位置を進めるだけで、持っている値を空にしない(3 件)
  - `try_次の三角形の番号を取り出す`(`crates/blitz_collision/src/三角形網/覆いに触れる三角形の走査def.rs:58`)
  - `try_次の葉の識別子を取り出す`(`crates/blitz_collision/src/動く形の空間索引/覆いに触れる葉の走査def.rs:38`)
  - `次の視点の前段を取り出す`(`crates/blitz_render/src/vulkan/frame/record/フレームのグラフの組み立て/前段を割り当てた視点def.rs:48`)
- 刻みを進めることが主で、呼ばれた処理を集めて返すのは結果の報告(試験の道具)(2 件)
  - `刻みを1本進めて呼ばれた処理を取り出す`(`crates/blitz_app/src/世界実行def/固定刻みの順序test準備.rs:31`)
  - `刻みを1本進めて呼ばれた周期を取り出す`(`crates/blitz_app/src/世界実行def/固定刻みの順序test準備.rs:42`)
- 変換が主(描画対象の一覧を束の描画入力へ変える)(1 件)
  - `変換して取り出す`(`crates/blitz_scene_conversion/src/テストツール/仕様/材質の数と可視個体区間.rs:9`)
- ディスクリプタのプールから割り当て、並びを分けて束ねる。手元から渡すのでなく作る(1 件)
  - `try_段ごとのセットを取り出す`(`crates/blitz_render/src/vulkan/bloom/descriptor/allocate.rs:37`)
- 手元を空にしない(確定した入力は残り、押した瞬間の操作を配ったという旗だけを下ろす)(1 件)
  - `次の刻みぶんを取り出す`(`crates/blitz_app/src/input/操作入力の配り.rs:39`)

外したもののうち、`self` を使い切るものは `into〜`、文字列と報告から抜き出すものは `parse〜`、走査を進めるものは `iter〜` の形へ、別の回で直す候補である。規約は「書き手は、取り出しを日本語の『取り出す』で書かない」と決めているので、外した 101 件の名前も、どれも規約に合わないまま残る。名前が「取り出す」で終わらないが take〜 に当たるもの(blitz_app の `呼ばれた処理を取り出して空にする` など)も、この回の対象の外であり、別の回で直す。

## 迷ったもの

- `取り出す`(blitz_app のアニメーション再生): 引数の並びから、指定名のクリップか先頭のクリップを `swap_remove` で抜いて渡す自由関数である。手元は自分のフィールドでなく引数の並びだが、渡したものが並びに残らないので対象に入れた。指定名が無いと先頭を渡すので、`take指定名か先頭のクリップ` にした
- `取り出す` の2つ(blitz_collision の木の走査のスタック): 最後に積んだ位置を抜いて渡す(`pop` に当たる)。規約の操作の言葉に `pop` は無く、渡したものが手元に残らない点で `take〜` に当たるので、`take最後に積んだノードの位置` にした
- `iter取り出す`(blitz_editor の開いているシーンビューの Map): `extract_if` で閉じる番号のシーンビューを Map から抜き、順に返すイテレーターを返す。並びを順に返す点では `iter〜` だが、抜いたものが Map に残らないことが主なので、`take閉じるシーンビュー` にした
- `try_gpu転送のためにシーンデータを取り出す`(blitz_engine のストリーミングの調停): 準備済みのシーンを抜いて渡し、あわせて台帳へ GPU 転送の開始を記す。渡すことが主なので対象に入れ、`try_take_gpu転送するシーンデータ` にした
- `try_作用を取り出す` の3つ(blitz_sim): 剛体への作用と台帳の作用の側は、蓄積器を空のものと入れ替えて中身を渡すので `try_take作用` にした。物理刻みの工程の側は `&self` だが、引数の台帳から動的な剛体ぜんぶの作用を抜いて集めるので、何の作用かを言って `try_take動的な剛体の作用` にした
- `try_完了を取り出す`(blitz_engine のチャンクの読み込み): `&self` で、ワーカーからのチャンネルを `try_recv` で受ける。`&self` なのはチャンネルの受け手が中で書き換わるためであり、受け取ったものはチャンネルに残らない。待ち行列から `pop_front` で抜くものと同じ形なので対象に入れ、`try_takeチャンク読込完了` にした
- `次の刻みぶんを取り出す`(blitz_app の操作入力の配り): 1回目は押した瞬間の操作を含む入力を渡し、2回目からは落とした入力を渡す。確定した入力は手元に残るので、対象から外した
- `結果を取り出す` の2つ(blitz_editor のシーンビュー4つの GPU 時間の計測): 渡すのはシーンビュー4つの GPU 時間の観測結果なので、`take観測結果` にした

## 前と後の名前

前と後の名前の対応は、同じフォルダの `take の前と後の名前.tsv` に、クレート・場所・今の名前・新しい名前の4列で置く。

## 進み具合

単位は、型「取り出す」の置き換えを9つのクレートの順(blitz_editor_core → blitz_collision → blitz_design_verification → blitz_display → blitz_engine → blitz_sim → blitz_render → blitz_editor → blitz_app)に行う1つである。名前の置き換えは、表の行ごとに VS Code の LSP の rename を呼ぶ道具(大佐の作業場の `rename_batch.mjs`)で行い、残った参照の検査・コメントの中の名前の追随・clippy・test・クレートごとのコミットまでを兵士が行った。blitz_engine の `try_take_gpu転送するシーンデータ` の呼び出しが blitz_app にあり、その変更は blitz_engine のコミットに入っている。

| 単位 | 件数 | 状態 | 兵士 | トークン | 弾かれた回数と理由 | 直し |
|---|---|---|---|---|---|---|
| 取り出す(9つのクレート) | 21 | 完了 | 兵士Haiku高 | 約 8.4 万 | 0 | なし |

大佐は、コミットの差分の各まとまりで、消した行へ表の対応を当てると足した行と一致することと、消した `取り出す` の呼び出しがどれも表の関数(木の走査のスタック・ファイル置き場・部分の書き換えの待ち行列・アニメーション再生)を指していることを確かめた。表の外の `取り出す`(作用の蓄積器・語list など)は残っている。兵士は `cargo fmt` を走らせず、大佐が最後に `cargo fmt --all --check` で確かめた。
