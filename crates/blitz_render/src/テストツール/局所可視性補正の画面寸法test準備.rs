//! @purpose @explain 局所可視性補正の検査が共通で使う画面の寸法と射影。受け取るものは無く、返すのは検査する幅・高さと、
//! その寸法に合わせた透視投影の量・画像の寸法である。
//!
//! 画面は遮蔽半径が画面の一部だけを覆う広さと、テストの実行時間の釣り合いで決めた寸法に固定する。

#![allow(clippy::unwrap_used)]

use blitz_math::{メートル, ラジアン, 画素内ずらし, 縦横比};

use crate::テストツール::単精度へ狭めるtest準備::calc整数を単精度へ狭めた値;
use crate::局所可視性補正::画像の寸法;
use blitz_math::透視投影の量;

pub(crate) const 検査する幅: u32 = 96;
pub(crate) const 検査する高さ: u32 = 72;
pub(crate) fn 検査する射影() -> 透視投影の量 {
    透視投影の量::try_new(
        メートル::new(0.1),
        メートル::new(10000.0),
        ラジアン::new(std::f32::consts::FRAC_PI_3),
        縦横比::try_new(calc整数を単精度へ狭めた値(検査する幅) / calc整数を単精度へ狭めた値(検査する高さ)).unwrap(),
        画素内ずらし::ずらさない(),
    )
    .unwrap()
}

pub(crate) fn 検査する寸法() -> 画像の寸法 {
    画像の寸法::try_new(検査する幅, 検査する高さ).unwrap()
}
