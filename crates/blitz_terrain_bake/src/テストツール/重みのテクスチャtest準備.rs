//! @explain 重みのテクスチャの回帰テストの準備。担当するのは、北端だけ別の層で塗った非対称な格子と、テクスチャの画素列からテクセルを読むことである。

#![allow(clippy::unwrap_used)]

use crate::{地表層の数, 地表材質の重み格子, 地表材質の重み格子諸元};

pub(crate) const 一辺: u32 = 3;

/// @explain @purpose 北端(Z=0)の行だけを層2(岩)で塗り、それ以外を層0(草)で塗った格子。X方向にも値を変えて列の取り違えを検出する。
pub(crate) fn 北端だけ岩の格子() -> 地表材質の重み格子 {
    let 諸元 = 地表材質の重み格子諸元::try_new(一辺).unwrap();
    let mut 重み一覧 = Vec::new();
    for z in 0..一辺 {
        for x in 0..一辺 {
            let 目印 = u8::try_from(x).unwrap();
            if z == 0 {
                重み一覧.extend_from_slice(&[目印, 0, 255, 0]);
            } else {
                重み一覧.extend_from_slice(&[255, 0, 目印, 0]);
            }
        }
    }
    地表材質の重み格子::try_new(諸元, 重み一覧).unwrap()
}

pub(crate) fn テクセルを参照する(画素列: &[u8], 行番号: u32, 列番号: u32) -> [u8; 地表層の数] {
    let 開始 = usize::try_from((行番号 * 一辺 + 列番号) * 4).unwrap();
    画素列[開始..開始 + 地表層の数].try_into().unwrap()
}
