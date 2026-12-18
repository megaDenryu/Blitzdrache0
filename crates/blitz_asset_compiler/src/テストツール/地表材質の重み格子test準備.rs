//! @explain @purpose 地表材質の重み格子の検査が共通して使う材料。行と列の取り違えが検出できる非対称な格子を作る。

#![allow(clippy::unwrap_used)]

use blitz_terrain_bake::{地表材質の重み格子, 地表材質の重み格子諸元};

pub(crate) const 一辺: u32 = 3;

/// @explain @purpose 標本ごとに違う重みを持つ格子。X方向とZ方向で値の増え方を変えるため、行と列の取り違えが検出できる。
pub(crate) fn calc非対称な格子() -> 地表材質の重み格子 {
    let 諸元 = 地表材質の重み格子諸元::try_new(一辺).unwrap();
    let mut 重み一覧 = Vec::new();
    for z in 0..一辺 {
        for x in 0..一辺 {
            let 草 = u8::try_from(x).unwrap();
            let 泥 = u8::try_from(z * 10).unwrap();
            重み一覧.extend_from_slice(&[草, 泥, 7, 9]);
        }
    }
    地表材質の重み格子::try_new(諸元, 重み一覧).unwrap()
}
