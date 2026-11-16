# 単位の量の `new` の呼び出しの分類(単位 G0)

本文の旧い保存形式の型・識別子・パスは、完了した作業の当時の対象を示す。`版一の本体def.rs` と `版1の設定の保存の形def.rs` および旧い番号の変換は削除済みであり、現在の参照先ではない。現在の保存形式の契約は `_doc/設計/ファイル形式の版の設計.md` にある。

状態: 調べの結果。コードは書いていない。対象は、`crates` と `xtask` の `blitz_math` の外の本番のコード(テストのファイルと `#[cfg(test)]` 以降を除く)で、`メートル`・`秒`・`ラジアン`・`メートル毎秒`・`メートル毎秒毎秒`・`ラジアン毎秒`・`平方メートル`・`逆メートル`・`ニュートン`・`ニュートン秒`・`ニュートンメートル`・`ニュートンメートル秒`・`キログラムメートル`・`キログラム平方メートル`・`大域メートル`・`大域秒` の16の型の `〈型〉::new(` を呼ぶ箇所である。

## 調べ方と読み方

- 探し方は、型名の前が識別子の文字でないことを正規表現の否定の先読みで確かめる方法である(`大域メートル::new(` を `メートル::new(` と数えない)。行番号は、作業ツリーを走査した時点のものである。同じ作業ツリーでリーダーの大佐の兵士が編集しているため、数行ずれることがある。
- 本番とテストの分け方は、パスに `tests`・`テストツール`・`test準備`・`足場` を含むファイルと、ファイルの中の最初の `#[cfg(test)]` 以降の行をテストとした。
- 数のリテラル(`1.0`・`-0.5`・`1_000.0`)と大文字の定数(`FRAC_PI_2` など)を引数に渡す呼び出しは、命令どおり分類の対象から外した。これを (b) の件数に足してはいない。引数に `f32::INFINITY` を渡すものは定数だが番兵なので (c) に入れた。
- (a) は、プログラムの外から来た値と、その場で非有限になりうる計算(変数での割り算・`asin`・`tan`・`rem_euclid`・`powf` など)である。(c) は番兵である。(b) は、それ以外の有限の量から計算した値である。
- 引数が変数のものは、変数の定義(関数の引数か `let` か)を見たが、関数の引数を呼び出し元までは全部たどっていない。(b) のうち、生の `f32`・`f64`・`[f32; 3]` の関数引数をそのまま `new` へ渡すものは、「(b) のうち生の数を引数で受けて渡すもの」の件数と一覧を別に書いた。呼び出し元が外から来た値を渡していれば、その単位が (a) に直す。

## クレートごとの件数と受け持つ単位

| クレート | 本番の `new`(リテラルと定数を含む全体) | (a) | (b) | (c) | (b) のうち生の数の引数 | テスト(非有限を渡す所) | 受け持つ単位 |
|---|---|---|---|---|---|---|---|
| blitz_app | 144 | 19 | 85 | 0 | 8 | 0 | G3(布の構築)・G4(カメラ周辺の呼び出し側)・G5(アセット読み込みの呼び出し側)。残りは表に受け持ちが無い(G9の「ほか」に入れるのを提案) |
| blitz_engine | 112 | 20 | 63 | 0 | 16 | 10 | G4(camera・visibility・animation/evaluate)・G5(asset)・G6(並びの順のみ、new は無い)。lighting・sky・time・streaming・高さ場・世界の形への問い合わせは表に受け持ちが無い |
| blitz_sim | 99 | 0 | 69 | 0 | 13 | 9 | G2(剛体・contact)・G3(xpbd・cloth・拘束グラフ)。contact は表に明記が無く G2 を提案 |
| blitz_render | 98 | 10 | 66 | 0 | 4 | 12 | G9 |
| blitz_chunk_editing_core | 68 | 23 | 33 | 0 | 7 | 2 | G9 |
| blitz_game | 61 | 0 | 34 | 0 | 2 | 0 | G9(カメラの呼び出し側は G4) |
| blitz_chunk_editing_view | 56 | 15 | 33 | 0 | 0 | 0 | G9(カメラの呼び出し側は G4) |
| blitz_asset_compiler | 36 | 6 | 17 | 2 | 7 | 0 | G5(glTFと世界のアセット型の呼び出し側)・G7(片付け)・G8(建物の入口方向)。遠景地形・高さ場・loader/joint は表に明記が無い(G7 を提案) |
| blitz_editor | 24 | 8 | 9 | 0 | 0 | 1 | G9(カメラの呼び出し側は G4) |
| blitz_assembly | 16 | 0 | 12 | 0 | 0 | 3 | G9 |
| blitz_appearance | 13 | 0 | 11 | 0 | 1 | 0 | G9 |
| blitz_collision | 8 | 0 | 8 | 0 | 3 | 1 | G8(局所の箱の覆い)・残りは G9 |
| blitz_esca | 5 | 0 | 3 | 0 | 0 | 0 | G9 |
| blitz_scene_conversion | 3 | 0 | 2 | 0 | 0 | 0 | G9 |
| xtask | 1 | 0 | 1 | 0 | 0 | 0 | G9(ほか) |
| 合計 | 744 | 101 | 446 | 2 | 61 | 38 | |

(b) の件数は、リテラルと定数を除いた残りの、有限の量から計算した値の呼び出しである。テストの欄の件数は、この文書の後ろのテストの一覧の行数である。

## (c) 番兵(2件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_asset_compiler/src/遠景地形/gap.rs:19` | メートル | `f32::INFINITY` | 最小隙間の初期値。最初の標本が必ず下回るための「まだ標本が無い」を表す番兵 |
| `blitz_asset_compiler/src/遠景地形/sink.rs:54` | メートル | `f32::INFINITY` | 安全幅が有限かを比較で調べるための上限の番兵 |

この2件は `Option<メートル>` などへ直す候補である。番兵を `new` に渡す形は、契約1のあとで panic になる。

## (a) 外から来た値と、その場で非有限になりうる計算

### blitz_app(19件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_app/src/cli/ストリーミング起動設定def/固定経路.rs:32` | 大域メートル | `self.一フレーム移動量メートル` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/ストリーミング起動設定def/固定経路.rs:38` | 大域メートル | `東メートル` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/ストリーミング起動設定def/固定経路.rs:38` | 大域メートル | `南メートル` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/個体詳細段の引数.rs:19` | メートル | `刻み` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/影の引数.rs:48` | メートル | `長さ` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/影の引数.rs:55` | メートル | `長さ` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/影の引数.rs:65` | メートル | `長さ` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/時刻と天空の設定.rs:81` | 大域秒 | `秒` | 起動引数の文字列を parse した値 |
| `blitz_app/src/cli/配置の引数.rs:77` | メートル | `ずれ` | 起動引数の文字列を parse した値 |
| `blitz_app/src/input/confirm.rs:31` | ラジアン | `ヨー差分` | OSのポインタとキーの入力から計算した角 |
| `blitz_app/src/input/confirm.rs:32` | ラジアン | `ピッチ差分` | OSのポインタとキーの入力から計算した角 |
| `blitz_app/src/reports/xpbd並列方式の計測/comparison.rs:45` | メートル | `成分[0]` | GPUから読み戻した値 |
| `blitz_app/src/reports/xpbd並列方式の計測/comparison.rs:45` | メートル | `成分[1]` | GPUから読み戻した値 |
| `blitz_app/src/reports/xpbd並列方式の計測/comparison.rs:45` | メートル | `成分[2]` | GPUから読み戻した値 |
| `blitz_app/src/reports/布のxpbd参照比較/comparison.rs:56` | メートル | `成分[0]` | GPUから読み戻した値 |
| `blitz_app/src/reports/布のxpbd参照比較/comparison.rs:56` | メートル | `成分[1]` | GPUから読み戻した値 |
| `blitz_app/src/reports/布のxpbd参照比較/comparison.rs:56` | メートル | `成分[2]` | GPUから読み戻した値 |
| `blitz_app/src/reports/布のxpbd参照比較/stiffness.rs:21` | 秒 | `1.0 / f32::from(u16::try_from(刻み幅の分母).unwrap_or(u16::MAX))` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_app/src/reports/布のxpbd参照比較/曲げの剛性.rs:26` | 秒 | `1.0 / f32::from(u16::try_from(刻み幅の分母).unwrap_or(u16::MAX))` | その場で非有限になりうる計算: 変数での割り算 |

### blitz_engine(20件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_engine/src/animation/evaluate.rs:38` | メートル | `値[0]` | glTFのアニメーションの値(実行時形式から読んだ値) |
| `blitz_engine/src/animation/evaluate.rs:38` | メートル | `値[1]` | glTFのアニメーションの値(実行時形式から読んだ値) |
| `blitz_engine/src/animation/evaluate.rs:38` | メートル | `値[2]` | glTFのアニメーションの値(実行時形式から読んだ値) |
| `blitz_engine/src/animation/evaluate.rs:46` | 秒 | `時刻.値().rem_euclid(継続)` | glTFのアニメーションの値(実行時形式から読んだ値) |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/animation.rs:52` | 秒 | `継続秒` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/animation/channel.rs:56` | 秒 | `現在` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:48` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:48` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:48` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:50` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:50` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/scene/要素の読み取り/静的物理形状の読み取り.rs:50` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/高さ場の版1/read.rs:16` | 大域メートル | `入力.try_f64()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/高さ場の版1/read.rs:17` | 大域メートル | `入力.try_f64()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/高さ場の版1/read.rs:18` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/asset/実行時形式/高さ場の版1/read.rs:26` | メートル | `入力.try_f32()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_engine/src/sky/atmosphere/密度分布def.rs:59` | 逆メートル | `1.0 / 上り幅` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_engine/src/sky/atmosphere/密度分布def.rs:60` | 逆メートル | `-1.0 / 下り幅` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_engine/src/sky/太陽方向def.rs:61` | ラジアン | `self.天頂余弦().値().asin()` | その場で非有限になりうる計算: .asin() が非有限になりうる計算 |
| `blitz_engine/src/time/世界時刻def.rs:43` | 大域秒 | `self.紀元からの経過.値().rem_euclid(周期)` | その場で非有限になりうる計算: .rem_euclid( が非有限になりうる計算 |

### blitz_render(10件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_render/src/atmosphere/medium/密度分布.rs:46` | 逆メートル | `1.0 / 上り幅` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/atmosphere/medium/密度分布.rs:47` | 逆メートル | `-1.0 / 下り幅` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/cascade/build.rs:51` | メートル | `半幅.値() * 2.0 / 解像度.実数のテクセル数()` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/cascade/平行投影の中央の奥行き範囲def.rs:63` | メートル | `2.0_f32.powf(長さ.log2().ceil())` | その場で非有限になりうる計算: .powf( が非有限になりうる計算 |
| `blitz_render/src/クラスタ多光源/奥行きの薄切り.rs:42` | メートル | `単精度へ狭める(近 * (遠 / 近).powf(境界の番号 / f64::from(分割数)))` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/クラスタ多光源/平行投影の奥行きの薄切り.rs:40` | メートル | `単精度へ狭める(近 + (遠 - 近) * f64::from(境界の番号) / f64::from(分割数))` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/局所可視性補正/位置を戻す射影の量def/平行投影の位置の戻し方.rs:56` | メートル | `self.縦の長さ().値() / 画面の縦の画素数` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/局所可視性補正/位置を戻す射影の量def/透視投影の位置の戻し方.rs:57` | メートル | `2.0 * self.縦視野角の半角の正接() * 奥行き.値() / 画面の縦の画素数` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/局所可視性補正/形と視線の交わり.rs:48` | メートル | `距離 / 視線の長さ` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_render/src/局所可視性補正/形と視線の交わり.rs:63` | メートル | `(判別式.sqrt() - 1.0) / (2.0 * 二次の係数)` | その場で非有限になりうる計算: 変数での割り算 |

### blitz_chunk_editing_core(23件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_chunk_editing_core/src/世界/世界の高さの格子def.rs:137` | 大域メートル | `合計.値() / f64::from(件数)` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_chunk_editing_core/src/保存の形def/保存の形の読み取りdef.rs:42` | メートル | `f32::from_le_bytes(self.読み進め.固定の長さを読む().ok_or(足りない)?)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/動物の区画の内容def.rs:48` | 大域メートル | `f64::from_le_bytes(バイト列)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/区画の内容def.rs:47` | メートル | `f32::from_le_bytes(*四バイト)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:82` | 大域メートル | `f64::from_le_bytes(読み進め.try_固定の長さを読む()?)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:83` | 大域メートル | `f64::from_le_bytes(読み進め.try_固定の長さを読む()?)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:84` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:85` | ラジアン | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:86` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/建物の区画の内容def.rs:87` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/散布の区画の内容def.rs:16` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/版一の本体def.rs:33` | メートル | `f32::from_le_bytes(*一辺の長さ)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/版一の本体def.rs:38` | メートル | `f32::from_le_bytes(*四バイト)` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/見下ろし図の下書きの区画の内容def.rs:66` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/見下ろし図の下書きの区画の内容def.rs:70` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/見下ろし図の下書きの区画の内容def.rs:71` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/見下ろし図の下書きの区画の内容def.rs:81` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/道路の区画の内容def.rs:51` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/道路の区画の内容def.rs:52` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/道路の区画の内容def.rs:53` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/道路の区画の内容def.rs:56` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/保存の形def/道路の区画の内容def.rs:57` | メートル | `読み進め.try_単精度の値を読む()?` | ファイルまたはバイト列から読んだ値 |
| `blitz_chunk_editing_core/src/配置情報/欄の値の単位の値への変換def.rs:32` | 大域メートル | `数.値()` | 利用者がUIへ入力した値 |

### blitz_chunk_editing_view(15件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_chunk_editing_view/src/ギズモ/ギズモのつかみdef.rs:74` | メートル | `位置` | その場で非有限になりうる計算: 変数での割り算 |
| `blitz_chunk_editing_view/src/建物と散布/建物と散布のパネルdef/建物と散布のパネルの木.rs:72` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/材質の筆の設定def.rs:125` | メートル | `値.round()` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/筆の設定def/筆の設定の変更の定義.rs:26` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/筆の設定def/筆の設定の変更の定義.rs:32` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/等高線の編集def/等高線の項目の木.rs:26` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/等高線の編集def/等高線の項目の木.rs:49` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/等高線の編集def/等高線の項目の木.rs:52` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/等高線の編集def/等高線の項目の木.rs:60` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/粗マスの編集def/粗マスの項目の木.rs:32` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/粗マスの編集def/粗マスの項目の木.rs:59` | メートル | `打つ高さ` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/粗マスの編集def/粗マスの項目の木.rs:62` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/見下ろし図の編集/粗マスの編集def/粗マスの項目の木.rs:65` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/道路の編集/道路のパネルの部品.rs:61` | メートル | `値` | 利用者がUIへ入力した値 |
| `blitz_chunk_editing_view/src/道路の編集/道路のパネルの部品.rs:62` | メートル | `値` | 利用者がUIへ入力した値 |

### blitz_asset_compiler(6件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_asset_compiler/src/loader/joint/declaration.rs:48` | メートル | `成分[0]` | ファイルまたはバイト列から読んだ値 |
| `blitz_asset_compiler/src/loader/joint/declaration.rs:48` | メートル | `成分[1]` | ファイルまたはバイト列から読んだ値 |
| `blitz_asset_compiler/src/loader/joint/declaration.rs:48` | メートル | `成分[2]` | ファイルまたはバイト列から読んだ値 |
| `blitz_asset_compiler/src/loader/joint/接合面の読み取り.rs:25` | メートル | `読み取り.try_数(幅のキー)?` | ファイルまたはバイト列から読んだ値 |
| `blitz_asset_compiler/src/loader/joint/接合面の読み取り.rs:25` | メートル | `読み取り.try_数(高さのキー)?` | ファイルまたはバイト列から読んだ値 |
| `blitz_asset_compiler/src/loader/joint/接合面の読み取り.rs:26` | メートル | `読み取り.try_数(直径のキー)?` | ファイルまたはバイト列から読んだ値 |

### blitz_editor(8件)

| ファイル:行 | 型 | 引数 | 理由 |
|---|---|---|---|
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/シーンビューの状態の保存の形def.rs:68` | ラジアン | `self.方位` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/シーンビューの状態の保存の形def.rs:68` | ラジアン | `self.見下ろす角` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/シーンビューの状態の保存の形def.rs:68` | メートル | `self.注視点までの距離` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/版1の設定の保存の形def.rs:57` | ラジアン | `視点.方位` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/版1の設定の保存の形def.rs:57` | ラジアン | `視点.見下ろす角` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/エディターの利用者ごとの設定def/設定の保存の形def/版1の設定の保存の形def.rs:57` | メートル | `視点.注視点までの距離` | 保存ファイルの形から戻す値(設定の保存の形) |
| `blitz_editor/src/シーンビューdef/シーンビューのカメラdef/映し方を持つカメラdef/映す範囲の縦の長さdef.rs:35` | メートル | `2.0 * 距離.値() * (縦の視野角.値() * 0.5).tan()` | その場で非有限になりうる計算: .tan() が非有限になりうる計算 |
| `blitz_editor/src/シーンビューdef/シーンビューのカメラdef/映し方を持つカメラdef/映す範囲の縦の長さdef.rs:41` | メートル | `self.0.値() / (2.0 * (縦の視野角.値() * 0.5).tan())` | その場で非有限になりうる計算: 変数での割り算 |

## (b) 有限の量から計算した値(クレートごとの件数)

| クレート | (b) の件数 | うち生の数を引数で受けて渡すもの |
|---|---|---|
| blitz_app | 85 | 8 |
| blitz_engine | 63 | 16 |
| blitz_sim | 69 | 13 |
| blitz_render | 66 | 4 |
| blitz_chunk_editing_core | 33 | 7 |
| blitz_game | 34 | 2 |
| blitz_chunk_editing_view | 33 | 0 |
| blitz_asset_compiler | 17 | 7 |
| blitz_editor | 9 | 0 |
| blitz_assembly | 12 | 0 |
| blitz_appearance | 11 | 1 |
| blitz_collision | 8 | 3 |
| blitz_esca | 3 | 0 |
| blitz_scene_conversion | 2 | 0 |
| xtask | 1 | 0 |

### (b) のうち、生の数を引数で受けてそのまま渡すもの(関数ごと)

呼び出し元の値の出どころは、全部はたどっていない。数のリテラルだけを渡す関数、同じクレートの内側の計算の結果だけを渡す関数が大半である。

- `blitz_app/src/app/streaming/統合経路.rs`: 39
- `blitz_app/src/app/シーンの初期ライティング/屋内の多光源の検収世界.rs`: 60
- `blitz_app/src/app/シーンの初期ライティング/植生の検収世界.rs`: 47
- `blitz_app/src/reports/遠方環境の消費の照合/projection.rs`: 20
- `blitz_appearance/src/時刻と天空と大気/視錐台の向きと最遠距離def.rs`: 49
- `blitz_asset_compiler/examples/部品の組み立て/tavern_recipe.rs`: 35,36
- `blitz_asset_compiler/src/vegetation/bounds.rs`: 26
- `blitz_asset_compiler/src/実行時形式へのコンパイル/world/組み立て規則の選択肢/酒場宿屋の規則.rs`: 78,79
- `blitz_chunk_editing_core/src/動物/置ける動物定義の表.rs`: 13
- `blitz_chunk_editing_core/src/建物/置ける建物の外形定義の表.rs`: 14
- `blitz_chunk_editing_core/src/見下ろし図/連結した折れ線def.rs`: 69
- `blitz_collision/src/shape/大域の箱の成分.rs`: 31
- `blitz_engine/src/asset/instance/coverage.rs`: 62
- `blitz_engine/src/lighting.rs`: 59
- `blitz_engine/src/sky/atmosphere/消散係数.rs`: 27,33
- `blitz_engine/src/sky/太陽天頂区間の境目通過の探索.rs`: 17
- `blitz_engine/src/visibility/個体境界球def.rs`: 62
- `blitz_game/src/キツネの場所巡りの道順.rs`: 31
- `blitz_render/src/atmosphere/quantity/消散係数rgb.rs`: 27
- `blitz_render/src/クラスタ多光源/セルの面の四角形.rs`: 38
- `blitz_sim/src/contact/normal_tangential_system/system_fixture.rs`: 35
- `blitz_sim/src/contact/pipeline/side_by_side_fixture.rs`: 34,42
- `blitz_sim/src/contact/scene/場面の幾何.rs`: 38,42
- `blitz_sim/src/contact/scene/許容差の境界の走査def.rs`: 29

## テスト: 非有限の値を 16 の型の `new` へ渡す所

テストのコードで、非有限の値を16の型の `new` へ渡す所である。補助関数を通すものは、呼び出し側の行を先に書き、`new` の行を出どころの欄に書いた。契約1のあとは、これらの `new` が panic するため、各テストの担当の単位は、`try_new` を通す形に直すか、下流の関数の拒み方を確かめる意図がまだ成り立つかを見て直すか消す。

| クレート | ファイル:行 | 型 | 非有限の値の出どころ | そのテストが確かめていること |
|---|---|---|---|---|
| blitz_assembly | `src/joint/接合点tests.rs:54` | メートル | ループ変数 `幅` が `f32::NAN` を含む | `接合面の形と寸法::try_from矩形の幅と高さ` が非有限と0以下の幅を拒む |
| blitz_assembly | `src/mating/法線方向のずらしtests.rs:85` | メートル | `f32::NAN` | `法線方向のずらし::try_new` が非有限を拒む |
| blitz_assembly | `src/mating/法線方向のずらしtests.rs:86` | メートル | `f32::INFINITY` | 同上 |
| blitz_collision | `src/テストツール/仕様/箱の生成.rs:61` | メートル | 補助関数 `局所の端([0.0, 0.0, f32::NAN])`。`new` は `src/テストツール/軸平行の直方体test準備.rs:6` | `軸平行の直方体::try_from二つの端` が非有限の端を拒む |
| blitz_engine | `src/ストリーミングtests.rs:10` | 大域メートル | 補助関数 `位置(f64::NAN, 0.0)`。`new` は `src/テストツール/チャンク格子test準備.rs:15` | `チャンク格子::try_calc必要集合` が非有限の位置を拒む |
| blitz_engine | `src/ストリーミングの固定経路tests.rs:15` | 大域メートル | ループ変数 `移動量` が `f64::NAN` を含む | `固定経路::try_new` が正でも有限でもない移動量を拒む |
| blitz_engine | `src/ストリーミングの固定経路tests.rs:21` | 大域メートル | 補助関数 `位置(f64::INFINITY)`。`new` は `src/テストツール/固定経路test準備.rs:15` | `固定経路::try_new` が非有限の端点を拒む |
| blitz_engine | `src/テストツール/仕様/時刻.rs:18` | 大域秒 | `f64::INFINITY`(回帰テスト `世界時刻は非有限の値を拒む`) | `世界時刻::try_new` が非有限を拒む。契約1のあとは `大域秒::new` 自身が panic するため、このテストは `try_new` を通す形に書き直す必要がある |
| blitz_engine | `src/テストツール/仕様/時刻.rs:19` | 大域秒 | `f64::NAN` | 同上 |
| blitz_engine | `src/時間再構成/履歴の採否tests.rs:66` | メートル | `f32::INFINITY` | `ビュー空間の奥行き::try_new` が非有限を拒む |
| blitz_engine | `src/自動露出/時間適応tests.rs:30` | 秒 | ループ変数 `経過` が `f32::NAN`・`f32::INFINITY` を含む | `try_calc次の適応状態` が負や非有限の経過秒を値域外Errorにする |
| blitz_engine | `src/静的物理形状/index/受け皿tests.rs:27` | 大域メートル | 補助関数 `大域の位置([f64::INFINITY, 0.0, 0.0])`。`new` は `src/テストツール/静的物理形状の問い合わせtest準備.rs:13` | `try_線分に触れうる子形状の候補を集める` が非有限の線分の端を拒む |
| blitz_engine | `src/静的物理形状/index/選別の縁tests.rs:70` | 大域メートル | 補助関数 `大域の位置([0.0, f64::NAN, 0.0])`。同じ `new` | 同上 |
| blitz_engine | `src/高さ場/線分の問い合わせtests.rs:40` | 大域メートル | 補助関数 `大域位置(11.0, f64::NAN, -19.0)`。`new` は `src/テストツール/高さ場の問い合わせtest準備.rs:14` | `find線分が最初に当たる地表` が非有限の端を拒む |
| blitz_render | `src/cascade/多段tests/明示の境界tests.rs:13` | メートル | `f32::INFINITY` | `明示の距離区分境界::try_new` が非有限の境界を拒む |
| blitz_render | `src/renderer/描画束一覧def/シーン描画資源def/描画対象資源def/書き換える頂点の最新の内容def/書き換える頂点の最新の内容tests.rs:12` | メートル | ループ変数 `値` が `f32::NAN`・`f32::INFINITY` を含む | `頂点の原点からの距離の上限::try_new` が正の有限値でない値を拒む |
| blitz_render | `src/クラスタ多光源/減衰tests.rs:13` | メートル | `f32::INFINITY` | `影響半径::try_new` が非有限を拒む |
| blitz_render | `src/クラスタ多光源/減衰tests.rs:14` | メートル | `f32::NAN` | 同上 |
| blitz_render | `src/テストツール/法則/クラスタ写像.rs:20` | メートル | `奥行き一覧` が `f32::NAN` を含む(法則のテスト) | どの画素と奥行きも格子の内側のセルへ落ちること。非数の奥行きの扱いも確かめている |
| blitz_render | `src/テストツール/法則/平行投影のセル添字.rs:17` | メートル | `奥行き一覧` が `f32::NAN` を含む(法則のテスト) | 同上(平行投影の写像) |
| blitz_render | `src/局所可視性補正/局所可視性補正tests/量の値オブジェクトtests.rs:22` | メートル | `f32::INFINITY` | `遮蔽半径::try_new` が正でない・非有限の長さを拒む |
| blitz_render | `src/布素材def/布の刻み幅def.rs:45` | 秒 | `f32::NAN`(定義ファイルの中のテスト) | `布の刻み幅::try_new` が正の有限値だけを通す |
| blitz_render | `src/ライティング入力tests.rs:48` | 大域メートル | 補助関数 `大域位置(f64::NAN, 0.0, 0.0)`。`new` は同じファイルの9行目 | `点光源入力::try_new` が非有限の位置を拒む |
| blitz_render | `src/ライティング入力tests.rs:57` | 大域メートル | 同上 | `影入力::try_new` が非有限の位置を拒む |
| blitz_render | `src/クラスタ多光源/平行投影の写像の材料の拒否tests.rs:27` | メートル | 補助関数 `奥行き範囲(近, 遠)` のループが `f32::NAN`・`f32::INFINITY` を含む。`new` は同じファイルの18行目 | `平行投影のクラスタの奥行き範囲::try_new` が非有限を拒む |
| blitz_render | `src/クラスタ多光源/平行投影の写像の材料の拒否tests.rs:35` | メートル | 補助関数 `半分の長さ(横, 縦)` のループが `f32::NAN`・`f32::INFINITY` を含む。`new` は同じファイルの22行目 | `平行投影の映す範囲の半分の長さ::try_new` が非有限を拒む |
| blitz_sim | `src/xpbd/distance_rest_length_domain_tests.rs:27` | メートル | `f32::NAN` | `静止長::try_new` が非数を拒む(拒まなければ補正と乗数が非数になることも確かめる) |
| blitz_sim | `src/xpbd/distance_rest_length_domain_tests.rs:48` | メートル | ループ変数 `長さ` が `f32::INFINITY`・`f32::NEG_INFINITY` | `静止長::try_new` が無限の静止長を拒む |
| blitz_sim | `src/xpbd/刻み幅def.rs:42` | 秒 | `f32::NAN`(定義ファイルの中のテスト) | `刻み幅::try_new` が正の有限値だけを通す |
| blitz_sim | `src/xpbd/静止角def.rs:54` | ラジアン | `f32::NAN`(定義ファイルの中のテスト) | `静止角::try_new` が半周までの有限の角だけを通す |
| blitz_sim | `src/xpbd/静止長def.rs:54` | メートル | `f32::NAN`(定義ファイルの中のテスト) | `静止長::try_new` が零と正の有限値だけを通す |
| blitz_sim | `src/xpbd/静止長def.rs:55` | メートル | `f32::INFINITY` | 同上 |
| blitz_sim | `src/xpbd/静止長def.rs:56` | メートル | `f32::NEG_INFINITY` | 同上 |
| blitz_sim | `src/テストツール/法則/静止長の定義域.rs:29` | メートル | 見本表の `長さ`(`f32::NAN`・`f32::INFINITY`・`f32::NEG_INFINITY`。19〜21行目) | `静止長::try_new` が負と非有限の静止長を、見本ごとに決まった理由のErrorで拒む(法則のテスト) |
| blitz_sim | `src/剛体の状態と作用/質量特性tests.rs:33` | キログラム平方メートル | `主慣性::from三成分の値(f32::NAN, 2.0, 3.0)` が内部で `new` を呼ぶ(同じファイルの15行目) | `質量特性::try_from質量の値と主慣性` が主慣性の非有限を軸番号つきで拒む。ファイル冒頭に「`主慣性::new` が非有限を拒む決まった変更で期待が変わる」と書いてある |
| blitz_chunk_editing_core | `src/テストツール/法則/水平の位置の高さの補間.rs:25` | メートル | 見本表の `東`(`f32::NAN`。49行目、名前「有限でない位置」) | `水平の位置の高さを補間する` が非有限の位置で高さなし(`None`)を返す(法則のテスト) |
| blitz_chunk_editing_core | `src/テストツール/法則/重なりと隣のチャンクの高さ.rs:22` | メートル | 見本表の `東`(`f32::NAN`。99行目、名前「有限でない位置」) | 世界の中の補間が非有限の位置で高さなしを返す(法則のテスト) |
| blitz_editor | `src/テストツール/法則/映す範囲の縦の長さに作れない値.rs:27` | メートル | 見本表の `長さ`(`f32::INFINITY`・`f32::NAN`。17〜18行目) | `映す範囲の縦の長さ::try_new` が無限大と数でない値を拒む(法則のテスト) |

## 迷った呼び出しと、大佐への知らせ

- テストの補助関数を通る経路は、補助関数の名前で全クレートの `NAN`・`INFINITY` を含む行を探して調べた。補助関数を3段以上重ねた経路や、値を変数に入れて離れた行で使う経路は、見落とした可能性がある。
- `blitz_engine/src/テストツール/仕様/カメラ.rs` の `ピッチの範囲は下限が上限を超える範囲と非数の端を拒む`(45・46行目)は、`ラジアン::度から(f32::NAN)` を通して非有限を渡す。`new` の呼び出しではないが、G1 が `ラジアン::度から` を `new`(panic する)で作る形にすると、このテストの意図(`ピッチの範囲::try_new` が非数を `Err` で拒む)が panic に変わる。`度から` は検査しない私有の組み立てを使うか、`try_度から` に分けるかを G1 が決める必要がある。
- `blitz_engine/src/テストツール/仕様/時刻.rs:18,19` は、リーダーの大佐の兵士が仕様の回帰テストに移したテストであり、`大域秒::new(非有限)` を前提にしている。契約1のあとでは panic になるため、このテスト自体の書き直しが要る。
- (a) の「変数での割り算」は、除数が 0 でないことを別の型が保証している場合は (b) に落ちる。定数の除数(`const 輪の分割数: u16 = 64`)と、割る前に `is_finite` と `> 0.0` を確かめている除数(`形と視線の交わり.rs:32`)は (b) にした。ほかは除数の出どころを現物で確かめていないため、担当の単位が確かめて (b) に戻してよい。
- `sqrt` は、二乗の和(`東 * 東 + 南 * 南` など)と、二乗の変数に掛かるものを (b) にした。非有限は入力がすでに非有限のときだけ起きるためである。それ以外の `sqrt`・`asin`・`tan`・`powf`・`rem_euclid` は (a) にした。
- `app/時間進行配線def/accumulator.rs:37` は `Duration::as_secs_f32` の結果であり、OS の時刻から来るが常に有限なので (b) にした。
- `blitz_app/src/app/時間帯/wiring/段差走査の上書き.rs:43` の `大域秒::new(撮影.一日内秒)` は、`撮影` が起動引数から来る構造体かもしれないが、出どころを確かめていないため (b) にした。担当の単位が確かめる。
- (c) の候補として、`INFINITY` を初期値にして最小・最大を畳む `let mut 最小 = f32::INFINITY` の形は多数あるが、結果を `new` に渡すのは入力が空でない場合に限る。空の入力で番兵が `new` に届く形は、探した範囲では見つからなかった。
- 同じ作業ツリーで他の兵士がテストのファイルを移している最中であり、この一覧の行番号は走査の時点のものである。