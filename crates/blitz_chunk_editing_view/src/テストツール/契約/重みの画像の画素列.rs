#![allow(clippy::unwrap_used, clippy::expect_used)]

use blitz_chunk_editing_core::地表材質::{地表材質の重み, 層の重み};
use blitz_chunk_editing_core::高さ場の格子の寸法;
use blitz_math::メートル;

use crate::識別色の地表の材質def::{try_toベイク用の重み格子, 重みの画像の画素列};

// @see 参照: `_doc/設計/ネイティブ版エディター基盤.md`「地表ペイントの約束」
#[test]
fn 重みの画像の画素列は南の行から順に東へ並び焼きの重みの画像と同じ並びである() {
    let 寸法 = 高さ場の格子の寸法::try_new(3, メートル::new(2.0)).unwrap();
    // @explain 格子点 (南の添字 j, 東の添字 i) の重みを、草を 255 - (3j + i)、泥を 3j + i にする。
    let 並び = (0..9u8).map(|番号| 層の重み::try_from草と泥と岩と砂の順の4バイト([255 - 番号, 番号, 0, 0]).unwrap()).collect();
    let 重み = 地表材質の重み::try_from重みlist(寸法, 並び).unwrap();
    let mut 画素列の作業領域 = 重みの画像の画素列::default();
    let 画素列 = 画素列の作業領域.try_地表材質の重みを画素列へ書き込む(&重み).unwrap().to_vec();
    let 泥の並び: Vec<u8> = 画素列.chunks(4).map(|画素| 画素[1]).collect();
    assert_eq!(泥の並び, vec![6, 7, 8, 3, 4, 5, 0, 1, 2], "画像の1行目は格子の南の端の行である");
    let テクスチャ = try_toベイク用の重み格子(&重み).unwrap().try_toテクスチャ().unwrap();
    assert_eq!(Some(画素列.as_slice()), テクスチャ.rgba8の原寸の画素列を返す(), "焼きの重みの画像と画素列が食い違う");
}
