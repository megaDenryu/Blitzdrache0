# U8b 材質の視線の向きを平行投影に対応させる

担当: 兵士(Opus)。先に `命令/共通.md` を読む。U2b1c の報告 `C:/Users/pokr301qup/Documents/Blitzdrache0_引き継ぎ/2026-10-14_PR245/報告_U2b1c.md` の、ビュー定数の書き込みの段を読む。

## 背景

材質の画素段は、視線の向きを `shaders/scene_surface.slang` の `surface.viewDir = normalize(viewUniform.cameraRelativePosition.xyz - input.relativePosition)` で求める。この式は、カメラの位置から画素へ向かう向きであり、透視投影でだけ正しい。平行投影では、どの画素でも視線の向きはカメラの前の向きの逆である(設計の文書 2.5 の材質の視線の向きの項)。視線の向きは、直接光の陰影(`direct_light_shading.slang`・`pbr.slang`)と遠方環境の間接光(`indirect_distant_environment.slang`)へ渡る。

ビュー定数(`shaders/view_uniform.slang` の `ViewUniform`、CPU の正本 `crates/blitz_render/src/vulkan/uniform/ビュー定数のバイト列.rs` と `ビュー定数内容def.rs`)は、今は映し方を運ばない。ビュー定数へ映し方を足すのは、この単位だけである(設計の文書 4.1)。ビュー定数を描画視点から書く工程(`renderer/シェーダー定数の書き込み/ビュー定数の書き込み.rs`)は U2b1c が書き換え終えている。

設計の文書: `C:/devs/Blitzdrache0/_doc/設計/映し方と描き方の実装の設計.md` の 2.5 の材質の視線の向きの項と 4.1。

## 触ってよい範囲

- `shaders/view_uniform.slang` と、視線の向きを求める材質の画素段のシェーダー(`shaders/scene_surface.slang`。ほかに `viewUniform.cameraRelativePosition` から視線の向きを求めている材質の画素段があれば、それも)
- `crates/blitz_render/src/vulkan/uniform/` のビュー定数の内容とバイト列とその試験(`シェーダーの構造体tests.rs`・`シェーダー定数のレイアウトtests.rs` など)
- `crates/blitz_render/src/renderer/シェーダー定数の書き込み/ビュー定数の書き込み.rs` とその試験(描画視点の映し方をビュー定数の内容へ渡す分だけ)
- `crates/blitz_render/src/描画視点def/平行投影への対応def.rs`(宣言を `対応している` へ変える1行と説明)
- 映し方の番号を定数の照合の表で突き合わせるなら、`xtask/src/conform/シェーダーの定数/table/` の新しい計算ごとのファイル(表の一覧 `table.rs` への登録は、要る行を報告に書く。統合員が足す)

触ってはいけない範囲: `vulkan/frame/record/`、`cascade/`・`クラスタ多光源/`・`局所可視性補正/`・`時間再構成/` とそれらのシェーダー、`renderer/draw_dispatch/`、`renderer/一フレームの描画/`。空と空中遠近のシェーダー(`sky_frame.slang`・`aerial_composite.slang`・`atmosphere_*`)は、平行投影の視点で走らない(背景の色で塗る視点は空と空中遠近を積まない。U2b2b)ため、変えない。

## 到達点

- ビュー定数が映し方の番号を運ぶ。番号は `vulkan/映し方のシェーダーの番号def.rs` の1つの関数から取る(局所可視性・時間再構成・クラスタのヘッダと同じ番号)。置き場は、今の未使用の成分(`cameraForward.w` や `pixelJitter.zw`)を使うか、新しい欄を足すかを兵士が決め、決めた理由をバイト列のファイルの冒頭に書く。バイト長を変えるなら、ビュー定数を使う全部のシェーダーとバッファの大きさが追随することを確かめる
- 材質の画素段の視線の向きは、透視投影では今と同じ式、平行投影ではカメラの前の向きの逆である。透視投影の結果を変えない
- 簡単な描き方の陰影(`simple_*.slang`)が視線の向きを使っていないことを確かめ、報告に書く
- 宣言を `対応している` へ変える。時間再構成の宣言が `対応していない` のため、`(完全な描き方, 平行投影)` は受け取らないままである

試験: 設計の文書5章の U8b の行(ビュー定数の並びの CPU の正本とシェーダーの写しの照合、平行投影の視点のビュー定数が映し方を運ぶ試験)。透視投影の視点のビュー定数のバイト列が、映し方の番号の位置を除いて前と同じであることも確かめる。

## 着手の順序

1. ビュー定数の内容とバイト列とシェーダーの宣言に映し方を足し、ビュー定数の書き込みが描画視点の映し方を渡し、並びと中身の試験を足してコミットする
2. 材質の画素段の視線の向きを映し方ごとにし、宣言を変え、宣言の試験を直してコミットする

見積もり: 15万(実績の見込み30万)。
