//! @explain @contract @coupled 布の参照計算がGPUの定数と同じ値で受ける条件。作った後に値は変わらない。速度減衰が0以上1以下であることは`速度減衰`の型が保証する。

use super::速度減衰係数def::速度減衰係数;
use crate::xpbd::刻み幅;
use crate::拘束グラフ::一様な加速度;

/// @explain 刻み幅・重力・速度減衰。速度減衰は仕上げが速度へ掛ける無次元の比である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 布の参照計算の条件 {
    刻み幅: 刻み幅,
    重力: 一様な加速度,
    速度減衰: 速度減衰係数,
}

impl 布の参照計算の条件 {
    pub fn new(刻み幅: 刻み幅, 重力: 一様な加速度, 速度減衰: 速度減衰係数) -> Self {
        Self { 刻み幅, 重力, 速度減衰 }
    }

    #[must_use]
    pub fn with刻み幅(&self, 刻み幅: 刻み幅) -> Self {
        Self { 刻み幅, ..*self }
    }

    pub fn 刻み幅(&self) -> 刻み幅 {
        self.刻み幅
    }

    pub fn 重力(&self) -> 一様な加速度 {
        self.重力
    }

    pub fn 速度減衰(&self) -> 速度減衰係数 {
        self.速度減衰
    }
}
