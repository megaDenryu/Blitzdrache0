//! @explain @purpose `メートル` の演算子のトレイト(`Add`・`Sub`・`Mul<f32>`・`Div`・`Div<秒>`)の実装。
//! 注意: `#[inline(always)]` を付けるのは、最適化なしの構築(`opt-level = 0`)でもゼロコストを保つためである。理由の全文は親の meter.rs の冒頭にある。

use std::ops::{Add, Div, Mul, Sub};

use super::super::メートル毎秒;
use super::super::秒;
use super::メートル;

impl Add for メートル {
    type Output = Self;
    #[inline(always)]
    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}

impl Sub for メートル {
    type Output = Self;
    #[inline(always)]
    fn sub(self, 右辺: Self) -> Self {
        Self(self.0 - 右辺.0)
    }
}

impl Mul<f32> for メートル {
    type Output = Self;
    #[inline(always)]
    fn mul(self, 倍率: f32) -> Self {
        Self(self.0 * 倍率)
    }
}

/// @explain 同じ次元どうしの比。無次元量になる。
impl Div for メートル {
    type Output = f32;
    #[inline(always)]
    fn div(self, 分母: Self) -> f32 {
        self.0 / 分母.0
    }
}

/// @explain 次元の合成: 距離 ÷ 時間 = 速度。
impl Div<秒> for メートル {
    type Output = メートル毎秒;
    #[inline(always)]
    fn div(self, 経過時間: 秒) -> メートル毎秒 {
        メートル毎秒::from検査なしの値(self.0 / 経過時間.値())
    }
}
