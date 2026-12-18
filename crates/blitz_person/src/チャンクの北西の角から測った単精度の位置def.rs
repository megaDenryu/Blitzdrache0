//! @explain チャンクの北西の角から測った単精度の位置: 人物を置いたチャンクの中の水平の位置。高さを持たない。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::チャンクの北西の角から測った単精度の位置の生成Error;

/// @explain @contract チャンクの北西の角から測った単精度の位置とは、チャンクの北西の角から東と南へ測った、有限で0以上の単精度の長さの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct チャンクの北西の角から測った単精度の位置 {
    東へ測った長さ: メートル,
    南へ測った長さ: メートル,
}

impl M不変Data for チャンクの北西の角から測った単精度の位置 {}
impl MValueObject for チャンクの北西の角から測った単精度の位置 {}

impl チャンクの北西の角から測った単精度の位置 {
    /// @explain @contract 東へ測った長さと南へ測った長さから作る。有限でないか負なら断る。
    pub fn try_from東と南へ測った長さ(東へ測った長さ: メートル, 南へ測った長さ: メートル) -> Result<Self, チャンクの北西の角から測った単精度の位置の生成Error> {
        if !有限で0以上か(東へ測った長さ) || !有限で0以上か(南へ測った長さ) {
            return Err(チャンクの北西の角から測った単精度の位置の生成Error);
        }
        Ok(Self { 東へ測った長さ, 南へ測った長さ })
    }

    pub fn 東へ測った長さ(&self) -> メートル {
        self.東へ測った長さ
    }

    pub fn 南へ測った長さ(&self) -> メートル {
        self.南へ測った長さ
    }
}

fn 有限で0以上か(長さ: メートル) -> bool {
    長さ.値().is_finite() && 長さ.値() >= 0.0
}
