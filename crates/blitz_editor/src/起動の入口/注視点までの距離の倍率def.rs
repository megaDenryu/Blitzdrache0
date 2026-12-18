//! @explain 注視点までの距離の倍率: 本体が入口の公開の値として見せる、シーンビューのカメラの注視点までの距離へ掛ける倍率。今の使い道は、ホイールの1目盛りあたりの注視点までの距離の倍率(`起動の入口::ホイールの1目盛りあたりの注視点までの距離の倍率`)だけである。
//! 開発用の起動は、この倍率と逆数を使って、ホイールを回した後に映す範囲の縦の長さを計算できる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain 注視点までの距離の倍率とは、シーンビューのカメラの注視点からの距離へ掛けて、距離を変える倍率のことである。1より大きければ離れ、1より小さければ寄る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 注視点までの距離の倍率 {
    倍率: f32,
}

impl M不変Data for 注視点までの距離の倍率 {}
impl MValueObject for 注視点までの距離の倍率 {}

impl 注視点までの距離の倍率 {
    /// @explain 本体の定数の倍率から作る。定数の定義でも使えるよう const である。
    pub(crate) const fn from倍率(倍率: f32) -> Self {
        Self { 倍率 }
    }

    pub fn calc倍率を掛けた長さ(self, 長さ: メートル) -> メートル {
        長さ * self.倍率
    }

    #[must_use]
    pub fn 逆数(self) -> Self {
        Self { 倍率: self.倍率.recip() }
    }
}
