//! 布の参照計算がGPUの定数と同じ値で受ける条件。作った後に値は変わらず、速度減衰はいつも有限である。

use thiserror::Error;

use crate::xpbd::刻み幅;
use crate::拘束グラフ::一様な加速度;

/// 布の参照計算の条件の生成が拒む入力。
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 布の参照計算の条件の生成Error {
    #[error("速度減衰が有限でない(指定値: {指定値})")]
    速度減衰が非有限 { 指定値: f32 },
}

/// 刻み幅・重力・速度減衰。速度減衰は仕上げが速度へ掛ける無次元の比である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 布の参照計算の条件 {
    刻み幅: 刻み幅,
    重力: 一様な加速度,
    速度減衰: f32,
}

impl 布の参照計算の条件 {
    pub fn try_new(刻み幅: 刻み幅, 重力: 一様な加速度, 速度減衰: f32) -> Result<Self, 布の参照計算の条件の生成Error> {
        if !速度減衰.is_finite() {
            return Err(布の参照計算の条件の生成Error::速度減衰が非有限 { 指定値: 速度減衰 });
        }
        Ok(Self { 刻み幅, 重力, 速度減衰 })
    }

    /// 刻み幅だけを替えた条件を返す。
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

    pub fn 速度減衰(&self) -> f32 {
        self.速度減衰
    }
}
