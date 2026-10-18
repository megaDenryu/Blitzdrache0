//! 縁の一致の検査が共通して使う材料。同じ大域の高さの関数から切り出した、東西に並ぶ2つのチャンクの高さ格子を作る。

#![allow(clippy::unwrap_used)]

use blitz_engine::チャンク座標;

use crate::アセット置き場::チャンクの高さ格子;
use blitz_terrain_bake::{try_高さ格子を切り出す, 高さ格子諸元};

pub(crate) const 辺分割数: u16 = 4;
pub(crate) const 重なり幅: u8 = 1;

pub(crate) fn 諸元() -> 高さ格子諸元 {
    高さ格子諸元::try_new(辺分割数, 重なり幅, 100.0).unwrap()
}

pub(crate) fn 大域の高さ(東: i16, 南: i16) -> f32 {
    f32::from(東) + f32::from(南) * 10.0
}

pub(crate) fn 東西に並ぶ二つの格子() -> Vec<チャンクの高さ格子> {
    [チャンク座標::new(0, 0), チャンク座標::new(1, 0)]
        .into_iter()
        .map(|座標| チャンクの高さ格子::new(座標, try_高さ格子を切り出す(諸元(), 座標, 大域の高さ).unwrap()))
        .collect()
}
