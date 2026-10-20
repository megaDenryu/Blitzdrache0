# print の対象

この文書は、端末(標準出力・標準エラー出力)へ文字を出す関数とメソッドの名前を、規約の操作の言葉の `print〜` へまとめて置き換えた回の、対象の一覧と前と後の名前の一覧である。決まりは `.claude/global-reference/規約/命名.md` の「操作の言葉」の表と、その下の項にある。

## 名前の決め方

- `print` の後ろに、何を出すかの名詞を日本語で直接続ける。後ろが英字で始まるときだけ `_` を挟む(`print_gpuメモリ統計`)
- `Result` を返すものは `try_print〜` にする
- 今の名前の名詞が「何の」を言えていないものは、本体が出しているものを読んで名詞を足す。足し方は2通りである
  - 1行だけを出す関数で、名詞が報告の中の項目しか言わないもの(`検証を出す`・`再現性を出す`・`題材を出す`・`一項目を表示する` など)は、規約の例(`print検証の表`)と同じく、出す形の語「行」を足す(`print検証層の行`・`print予算項目の行`)
  - 名詞が報告のどの部分かを言わないもの(`一覧を表示する`・`判定を表示する`・`表示する` など)は、本体が出す見出しと引数の型から名詞を取る(`printチャンク座標の一覧`・`print予算判定`・`print物量点の表`)
- 出すほかに値を返す関数も、出すことが主なら対象に入れる。この回の前に置き換えた `print遠方環境の表` が終了コードを返す前例に合わせる
- 名前の中の英語は、今の名前にあるもの(`gpu`・`cpu`・`xpbd`)だけである

## 対象

対象は、`crates/` と `xtask/` の Rust のコードで、名前が「〜を表示する」「〜を出す」「表示する」で終わり、本体が `println!`・`eprintln!` で文字を出すか、文字を出す関数を呼ぶ関数とメソッドである。`editor_server` は `crates/editor_server` にあり、当てはまる名前は無かった。`crates/blitz_app/src/main.rs` と `crates/blitz_app/src/reports/` の下で、この回の前に `print〜` にしたもの(`print終了時の報告` など)は表に入れない。

件数は 141 件である(blitz_app 96 件・blitz_asset_compiler 2 件・xtask 43 件)。

## 対象から外したもの

| 場所 | 名前 | 外した理由 |
|---|---|---|
| `crates/blitz_editor_view/src/エディターの画面def/お知らせの受け取り.rs:11` | `お知らせを出す` | 端末でなく画面へ出す |
| `crates/blitz_editor_view/src/エディターの画面def.rs:126` | `操作の一覧を出す` | 端末でなく画面へ出す |
| `crates/blitz_editor_view/src/操作の入口def.rs:33` | `操作の一覧を出す` | 端末でなく画面へ出す |
| `xtask/src/smoke/起動設定def.rs:66` | `開発uiを出す` | 起動設定の旗を立てて自分を返すだけで、文字を出さない |
| `xtask/src/設計関係のモデル/設計関係の抽出/宣言1件のフィールドの型の表記の抽出.rs:77` | `表記の宣言を出す` | 抽出の成果へ宣言を足すだけで、文字を出さない |
| `xtask/src/遠景/plan.rs:70` | `計画を表示する` | 文字列を返すだけで、出さない |
| `xtask/src/設計の検証.rs:65` | `構造の法則を検証して表示する` | 1行目で構造の法則を全件検証し、集計を返す。検証が主であり、`print〜` にするには検証を呼び出し側へ移す書き換えが要る。名前の置き換えでは済まない |
| テストの関数 9 件(`〜を出す` で終わる `#[test]`) | — | 名前は性質の文であり、関数は文字を出さない |

外したもののうち、`開発uiを出す`・`表記の宣言を出す`・`計画を表示する`・`構造の法則を検証して表示する` の4件は、規約の「〜を出す」「〜を表示する」を行き先で書き分ける項に合わないまま残る。別の回で、前の3件は中身に合う操作の言葉へ、最後の1件は検証と出すことを分けてから `print〜` へ直す。

## 名前の語尾が違うが、端末へ出すもの

名前が「〜を報告する」「〜を告げる」などで終わり、本体が `println!`・`eprintln!` を呼ぶ関数は、この回の対象の外である。この回の始めの時点で 225 件あった(blitz_app 38・blitz_asset_compiler 14・blitz_editor 9・blitz_editor_view 2・blitz_render 1・blitz_shader_spirv 2・editor_server 1・xtask 158)。この中には、コマンドの入口のように、出すことがほかの操作の一部にすぎないものも含まれる。`reports/` の下の、出すことだけをする関数(`reports/時間再構成.rs` の「〜を報告する」5件・`reports/動きベクトル.rs` の `報告する`・`見送りを報告する`・`reports/クラスタの割り当て.rs` の `読み戻せなかったことを告げる` など)は、次の回の候補である。

## 新しい名前を決めるのに迷ったもの

- `検証を出す`(xpbd並列方式の計測と、大気のベイク済み画像の2か所): 規約の例は `print検証の表` である。本体はどちらも、検証層の状況と指摘の件数を1行に出すだけで、表ではない。何の検証かを言うために「検証層」とし、形を「行」として `print検証層の行` にした
- `終了時報告を出す`: `print終了時の報告` にした。`アプリ` のメソッド `print終了時の報告` と同じ名前になる。メソッドは観測を集めてこの関数を呼び、この関数は集めた観測から報告の全節を出す。置き場が別(`app` のメソッドと `reports::終了時の報告` の自由関数)なので名前はぶつからない
- `硬さを出す` の2つ(`布のxpbd参照比較/lines.rs` と `布のxpbd参照比較/stiffness.rs`): lines の側は1つの条件の1行を出し、stiffness の側は条件を変えて参照計算を回し直し、条件ごとに lines の側を呼ぶ。stiffness の側を `print条件ごとの硬さ`、lines の側を `print硬さの行` にした。`曲げの硬さを出す` の2つも同じ形で `print条件ごとの曲げの硬さ` と `print曲げの硬さの行` にした。本体のエラーの文が使う「記録」は非推奨語なので、名前に取らなかった
- `差を出す`(布のxpbd参照比較): 本体の見出しが「布XPBD参照比較の差」であり、xpbd並列方式の計測の `参照との差を出す` と同じものを出すので、そろえて `print参照との差の行` にした
- `分布を表示する` と `統計を表示する`(実表示間隔): 前者は時間の一覧から統計を集めて出し、一覧が空なら空と出す。後者は集めた統計を1行に出す。`print分布の統計` と `print統計の行` にした
- `上限の無い統計を出す`: 上限が無いのは量であって統計ではないので、`print上限の無い量の統計` にした
- `見出しを出す`(遠方環境と遠方環境の派生表現の2か所): 同じモジュールの `print遠方環境の表`・`print遠方環境の派生表現の表` が出す表の見出しの行なので、どちらも `print表の見出し` にした
- `表示する`(xtask の ow4_bench・xpbdソルバーの計測・メモリの標本抽出): 名前が「〜を表示する」で終わらないが、端末へ出す関数で何を出すかを言っていないので、対象に入れた。見出しと引数の型から名詞を取った。xpbdソルバーの計測の `表示する` は、blitz_app の前例 `print_xpbd並列方式の計測表` と同じ表を出すので、同じ名前にした
- `会計を表示する`(ow4_bench): 本体は、台帳の最大の RAM と VRAM・読込と解除の件数・Vulkan の確保・プロセスの最大メモリを出す。`print資源の使用量` にした
- `突き合わせて表示する`・`一件を表示する`(ストリーミングの計測)と `結果を表示する`(原点移動の不変性): どれも出すほかに真偽か終了コードを返す。返す値は出したものから決まるので、前例の `print遠方環境の表` に合わせて対象に入れ、`print事象の順序の突き合わせ`・`print順序比較`・`print合否の一覧` にした

## 前と後の名前

場所の行番号は、置き換える前のものである。
### blitz_app

| 場所 | 今の名前 | 新しい名前 |
|---|---|---|
| `crates/blitz_app/src/reports/composition.rs:5` | `描画対象構成を表示する` | `print描画対象構成` |
| `crates/blitz_app/src/reports/composition.rs:14` | `ディスクリプタ索引上限を表示する` | `printディスクリプタ索引上限` |
| `crates/blitz_app/src/reports/composition.rs:23` | `描画視点構成を表示する` | `print描画視点構成` |
| `crates/blitz_app/src/reports/composition.rs:28` | `フレーム構成を表示する` | `printフレーム構成` |
| `crates/blitz_app/src/reports/composition.rs:35` | `座標変換を表示する` | `print座標変換の結果` |
| `crates/blitz_app/src/reports/cpu側のフレーム間隔.rs:5` | `フレーム時間統計を表示する` | `printフレーム時間統計` |
| `crates/blitz_app/src/reports/game.rs:15` | `ゲームの進行を表示する` | `printゲームの進行` |
| `crates/blitz_app/src/reports/game.rs:33` | `刻みが見た世界の形の版を表示する` | `print刻みが見た世界の形の版` |
| `crates/blitz_app/src/reports/game.rs:42` | `問い合わせ件数を表示する` | `print問い合わせ件数` |
| `crates/blitz_app/src/reports/game.rs:52` | `刻みの所要時間を表示する` | `print刻みの所要時間` |
| `crates/blitz_app/src/reports/game.rs:76` | `件数別の刻みの所要時間を表示する` | `print件数別の刻みの所要時間` |
| `crates/blitz_app/src/reports/gpuのフレーム別の標本.rs:12` | `パス別gpu時間のフレーム別生値を表示する` | `printパス別gpu時間のフレーム別生値` |
| `crates/blitz_app/src/reports/gpuメモリ統計.rs:3` | `gpuメモリ統計を表示する` | `print_gpuメモリ統計` |
| `crates/blitz_app/src/reports/gpu時間の表.rs:9` | `パス別gpu時間の表を表示する` | `printパス別gpu時間の表` |
| `crates/blitz_app/src/reports/streaming.rs:7` | `進行を表示する` | `printストリーミングの進行` |
| `crates/blitz_app/src/reports/streaming.rs:22` | `一覧を表示する` | `printチャンク座標の一覧` |
| `crates/blitz_app/src/reports/streaming.rs:30` | `判定を表示する` | `print予算判定` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:12` | `題材を出す` | `print題材の行` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:28` | `検証を出す` | `print検証層の行` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:34` | `再現性を出す` | `print再現性の行` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:45` | `収束を出す` | `print収束の行` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:55` | `参照との差を出す` | `print参照との差の行` |
| `crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs:62` | `資源を出す` | `print資源の行` |
| `crates/blitz_app/src/reports/クラスタの割り当て.rs:12` | `クラスタ割り当て統計を出す` | `printクラスタ割り当て統計` |
| `crates/blitz_app/src/reports/ストリーミングの要約.rs:6` | `ストリーミング要約を表示する` | `printストリーミング要約` |
| `crates/blitz_app/src/reports/ストリーミングの要約.rs:25` | `段別の束数を表示する` | `print段別の束数` |
| `crates/blitz_app/src/reports/ストリーミングの要約.rs:35` | `処理時間を表示する` | `printストリーミング処理時間` |
| `crates/blitz_app/src/reports/パスの並び.rs:11` | `最後のフレームのパスの並びを表示する` | `print最後のフレームのパスの並び` |
| `crates/blitz_app/src/reports/レンダラーのcpu区間.rs:3` | `レンダラーcpu区間を表示する` | `printレンダラーcpu区間` |
| `crates/blitz_app/src/reports/レンダラーのcpu区間.rs:17` | `区間を表示する` | `print区間の統計の行` |
| `crates/blitz_app/src/reports/可視個体の選別の区間.rs:7` | `可視個体の選別の区間を表示する` | `print可視個体の選別の区間` |
| `crates/blitz_app/src/reports/大気のパス.rs:13` | `大気のベイク済み画像生成パス数を表示する` | `print大気のベイク済み画像生成パス数` |
| `crates/blitz_app/src/reports/大気のパス.rs:19` | `間接照明生成パス数を表示する` | `print間接照明生成パス数` |
| `crates/blitz_app/src/reports/大気のパス.rs:26` | `間接照明生成パス数の見込みを表示する` | `print間接照明生成パス数の見込み` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/rows.rs:24` | `try_透過率の代表テクセルを出す` | `try_print透過率の代表テクセル` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/rows.rs:33` | `try_多重散乱の代表テクセルを出す` | `try_print多重散乱の代表テクセル` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/rows.rs:52` | `try_スカイビューの代表テクセルを出す` | `try_printスカイビューの代表テクセル` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/statistics.rs:8` | `透過率の統計を出す` | `print透過率の統計` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/statistics.rs:22` | `多重散乱の統計を出す` | `print多重散乱の統計` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/statistics.rs:26` | `スカイビューの統計を出す` | `printスカイビューの統計` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/statistics.rs:32` | `上限の無い統計を出す` | `print上限の無い量の統計` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/代表行.rs:7` | `代表行を出す` | `print代表行` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/実行の行.rs:11` | `検証を出す` | `print検証層の行` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/実行の行.rs:15` | `再現性を出す` | `print再現性の行` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/空中遠近の統計.rs:15` | `空中遠近の統計を出す` | `print空中遠近の統計` |
| `crates/blitz_app/src/reports/大気のベイク済み画像/空中遠近の行.rs:28` | `try_空中遠近の代表ボクセルを出す` | `try_print空中遠近の代表ボクセル` |
| `crates/blitz_app/src/reports/実表示間隔.rs:11` | `実表示間隔を表示する` | `print実表示間隔` |
| `crates/blitz_app/src/reports/実表示間隔.rs:29` | `内訳を表示する` | `print実表示観測の内訳` |
| `crates/blitz_app/src/reports/実表示間隔.rs:45` | `分布を表示する` | `print分布の統計` |
| `crates/blitz_app/src/reports/実表示間隔.rs:53` | `統計を表示する` | `print統計の行` |
| `crates/blitz_app/src/reports/局所可視性.rs:27` | `局所可視性の照合行を出す` | `print局所可視性の照合行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:9` | `題材を出す` | `print題材の行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:29` | `中止を出す` | `print中止の行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:33` | `差を出す` | `print参照との差の行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:48` | `拘束違反を出す` | `print拘束違反の行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:60` | `曲げの硬さを出す` | `print曲げの硬さの行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/lines.rs:81` | `硬さを出す` | `print硬さの行` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/stiffness.rs:18` | `硬さを出す` | `print条件ごとの硬さ` |
| `crates/blitz_app/src/reports/布のxpbd参照比較/曲げの剛性.rs:18` | `曲げの硬さを出す` | `print条件ごとの曲げの硬さ` |
| `crates/blitz_app/src/reports/布のxpbd参照比較.rs:21` | `参照比較を表示する` | `print布の参照比較` |
| `crates/blitz_app/src/reports/影の距離区分の割り当て.rs:11` | `影の距離区分の分け方を表示する` | `print影の距離区分の分け方` |
| `crates/blitz_app/src/reports/描画の発行/影を落とす側の距離.rs:14` | `キャスター距離分布を表示する` | `printキャスター距離分布` |
| `crates/blitz_app/src/reports/描画の発行/束縛の計器.rs:6` | `セット別束縛回数を表示する` | `printセット別束縛回数` |
| `crates/blitz_app/src/reports/描画の発行/束縛の計器.rs:13` | `材質資源表の要約を表示する` | `print材質資源表の要約` |
| `crates/blitz_app/src/reports/描画の発行.rs:17` | `描画発行内訳を表示する` | `print描画発行内訳` |
| `crates/blitz_app/src/reports/描画の発行.rs:24` | `パス別発行を表示する` | `printパス別描画発行` |
| `crates/blitz_app/src/reports/描画の発行.rs:47` | `シーン読込回数を表示する` | `printシーン読込回数` |
| `crates/blitz_app/src/reports/描画の発行.rs:53` | `段切替回数を表示する` | `print段切替回数` |
| `crates/blitz_app/src/reports/描画の発行.rs:59` | `可視材料登録数を表示する` | `print可視材料登録数` |
| `crates/blitz_app/src/reports/描画の発行.rs:67` | `可視個体の選別の計数を表示する` | `print可視個体の選別の計数` |
| `crates/blitz_app/src/reports/描画の発行.rs:77` | `距離区分の世界メートル毎テクセルを表示する` | `print距離区分の世界メートル毎テクセル` |
| `crates/blitz_app/src/reports/点光源の影.rs:8` | `点光源の影の記録内訳を表示する` | `print点光源の影の記録内訳` |
| `crates/blitz_app/src/reports/空の代表画素/row.rs:8` | `行を出す` | `print空の代表画素の行` |
| `crates/blitz_app/src/reports/空中遠近の最遠距離.rs:13` | `空中遠近の最遠距離を表示する` | `print空中遠近の最遠距離` |
| `crates/blitz_app/src/reports/終了時の報告/大気のベイク済み画像の生成パスの節.rs:10` | `大気のベイク済み画像の生成パス数の節を出す` | `print大気のベイク済み画像の生成パス数の節` |
| `crates/blitz_app/src/reports/終了時の報告/描画の発行の節.rs:10` | `描画発行の内訳の節を出す` | `print描画発行の内訳の節` |
| `crates/blitz_app/src/reports/終了時の報告.rs:19` | `終了時報告を出す` | `print終了時の報告` |
| `crates/blitz_app/src/reports/自動露出.rs:19` | `自動露出の照合行を出す` | `print自動露出の照合行` |
| `crates/blitz_app/src/reports/遠方環境/statistics.rs:6` | `統計を出す` | `print遠方環境の統計` |
| `crates/blitz_app/src/reports/遠方環境/キーの判定の行.rs:21` | `try_鍵の判定を出す` | `try_print鍵の判定` |
| `crates/blitz_app/src/reports/遠方環境/キーの判定の行.rs:45` | `行を出す` | `print鍵の判定の行` |
| `crates/blitz_app/src/reports/遠方環境/代表テクセルの行.rs:34` | `try_代表テクセルを出す` | `try_print代表テクセル` |
| `crates/blitz_app/src/reports/遠方環境/面境界の行.rs:10` | `面境界の連続性を出す` | `print面境界の連続性` |
| `crates/blitz_app/src/reports/遠方環境.rs:72` | `見出しを出す` | `print表の見出し` |
| `crates/blitz_app/src/reports/遠方環境のキー.rs:10` | `遠方環境の鍵を表示する` | `print遠方環境の鍵` |
| `crates/blitz_app/src/reports/遠方環境のキー.rs:22` | `太陽天頂区間を表示する` | `print太陽天頂区間` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/brdf_rows.rs:12` | `try_反射率積分表の代表を出す` | `try_print反射率積分表の代表テクセル` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/statistics.rs:6` | `立方体の統計を出す` | `print立方体の統計` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/statistics.rs:19` | `表の統計を出す` | `print反射率積分表の統計` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/代表テクセルの行.rs:21` | `代表テクセルを出す` | `print代表テクセル` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/代表テクセルの行.rs:34` | `鏡面の代表を出す` | `print鏡面の代表テクセル` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/代表テクセルの行.rs:54` | `行を出す` | `print代表テクセルの行` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/定数環境の行.rs:14` | `定数環境の判定を出す` | `print定数環境の判定` |
| `crates/blitz_app/src/reports/遠方環境の派生表現/方向性の行.rs:13` | `方向性の判定を出す` | `print方向性の判定` |
| `crates/blitz_app/src/reports/遠方環境の派生表現.rs:84` | `見出しを出す` | `print表の見出し` |
| `crates/blitz_app/src/reports/遠方環境の消費の照合/row.rs:14` | `行を出す` | `print代表板の行` |

### blitz_asset_compiler

| 場所 | 今の名前 | 新しい名前 |
|---|---|---|
| `crates/blitz_asset_compiler/src/実行時形式へのコンパイル/焼き上がりの報告.rs:15` | `焼き上がりの4行を出す` | `print焼き上がりの4行` |
| `crates/blitz_asset_compiler/src/部品で組んだ並び/tally.rs:50` | `報告を出す` | `print報告の行` |

### xtask

| 場所 | 今の名前 | 新しい名前 |
|---|---|---|
| `xtask/src/ibl_step/record.rs:36` | `表を表示する` | `print領域の集計の表` |
| `xtask/src/ow4_bench/budget.rs:30` | `表示する` | `print予算判定` |
| `xtask/src/ow4_bench/budget.rs:49` | `空を表示する` | `print空の定常合計` |
| `xtask/src/ow4_bench/budget.rs:57` | `一項目を表示する` | `print予算項目の行` |
| `xtask/src/ow4_bench/budget.rs:67` | `更新時を表示する` | `print更新時の区間` |
| `xtask/src/ow4_bench/budget.rs:74` | `世界メートル毎テクセルを表示する` | `print世界メートル毎テクセル` |
| `xtask/src/ow4_bench/table/comparison.rs:7` | `表示する` | `print物量点の突き合わせ` |
| `xtask/src/ow4_bench/table/comparison.rs:16` | `一行を表示する` | `print突き合わせの行` |
| `xtask/src/ow4_bench/table/counts.rs:5` | `表示する` | `print実行の計数` |
| `xtask/src/ow4_bench/table/実行の表示.rs:5` | `一覧を表示する` | `print実行の一覧` |
| `xtask/src/ow4_bench/table/実行の表示.rs:29` | `区間を表示する` | `print区間分布の行` |
| `xtask/src/ow4_bench/table/実行の表示.rs:33` | `会計を表示する` | `print資源の使用量` |
| `xtask/src/ow4_bench/table.rs:12` | `表示する` | `print物量点の表` |
| `xtask/src/ow4_bench/table.rs:19` | `大規模世界を表示する` | `print大規模世界の結果` |
| `xtask/src/ow4_bench/table.rs:24` | `実行ごとを表示する` | `print物量点の実行一覧` |
| `xtask/src/xpbdソルバーの計測/table.rs:6` | `表示する` | `print_xpbd並列方式の計測表` |
| `xtask/src/ゲームのパスの並びの照合.rs:82` | `並びを表示する` | `printパスの並び` |
| `xtask/src/コマンドui/usage.rs:7` | `使い方を表示する` | `print使い方` |
| `xtask/src/ストリーミングの計測/順序の比較.rs:15` | `突き合わせて表示する` | `print事象の順序の突き合わせ` |
| `xtask/src/ストリーミングの計測/順序の比較.rs:45` | `一件を表示する` | `print順序比較` |
| `xtask/src/メモリの標本抽出/sample.rs:42` | `表示する` | `print標本の行` |
| `xtask/src/原点移動の不変性/compare.rs:57` | `結果を表示する` | `print合否の一覧` |
| `xtask/src/型の分量/report.rs:7` | `上位を表示する` | `print型計測の上位` |
| `xtask/src/型の分量/report.rs:22` | `除いた生成物を表示する` | `print除いた生成物` |
| `xtask/src/型の分量/report.rs:31` | `引き当てられなかった実装ブロックを表示する` | `print引き当てられなかった実装ブロック` |
| `xtask/src/型の分量/report.rs:41` | `宣言が1つに決まらない所在を表示する` | `print宣言が1つに決まらない所在` |
| `xtask/src/多光源クラスタ/summary.rs:9` | `表を表示する` | `print光の件数ごとの表` |
| `xtask/src/大気のベイク済み画像/table.rs:10` | `表を出す` | `print大気のベイク済み画像の表` |
| `xtask/src/大気のベイク済み画像/table.rs:50` | `透過率の表を出す` | `print代表透過率の表` |
| `xtask/src/時刻別の空/report.rs:13` | `表を出す` | `print時刻別の領域実測の表` |
| `xtask/src/派生した環境.rs:48` | `表を出す` | `print派生表現の読み戻しの表` |
| `xtask/src/点光源の影/summary.rs:10` | `屋内の領域の表を表示する` | `print屋内の領域の表` |
| `xtask/src/点光源の影/summary.rs:18` | `夜の領域の表を表示する` | `print夜の領域の表` |
| `xtask/src/点光源の影/summary.rs:26` | `点光源の影の計器の表を表示する` | `print点光源の影の計器の表` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:19` | `抽出の内訳を表示する` | `print抽出の内訳` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:29` | `同一性の衝突の内訳を表示する` | `print同一性の衝突の内訳` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:47` | `概念の内訳を表示する` | `print概念の内訳` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:55` | `関係の内訳を表示する` | `print関係の内訳` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:71` | `構文ごとの件数を表示する` | `print構文ごとの件数` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:78` | `付いているマーカーの内訳を表示する` | `print付いているマーカーの内訳` |
| `xtask/src/設計の検証/抽出の内訳の表示.rs:89` | `抽出できなかった行の内訳を表示する` | `print抽出できなかった行の内訳` |
| `xtask/src/設計の検証.rs:55` | `欠落の件数を表示する` | `print欠落の件数` |
| `xtask/src/遠方環境.rs:54` | `表を出す` | `print遠方環境の読み戻しの表` |

## 進み具合

単位はクレートごとの3つである。どの単位も、名前の置き換えを、表の行ごとに VS Code の LSP の rename を呼ぶ道具(大佐の作業場の `rename_batch.mjs`)で行う。残った参照の検査・コメントの中の名前の追随・`cargo clippy -p <クレート> --all-targets -- -D warnings`・`cargo test -p <クレート>`・コミットまでを兵士が行う。blitz_asset_compiler と xtask は、xtask が blitz_asset_compiler に依存するため、同じ兵士が順に行う。

| 単位 | 件数 | 状態 | 兵士 | トークン | 弾かれた回数と理由 | 直し |
|---|---|---|---|---|---|---|
| blitz_asset_compiler | 2 | 実行中 | 兵士Haiku高 | — | — | — |
| xtask | 43 | 実行中 | 兵士Haiku高 | — | — | — |
| blitz_app | 96 | 実行中 | 兵士Haiku高 | — | — | — |

足場テストは足さない。
