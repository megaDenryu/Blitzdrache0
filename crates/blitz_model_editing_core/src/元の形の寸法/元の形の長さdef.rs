//! @explain @contract 元の形の長さ: 元の形の大きさに使う長さ。0メートルより大きく10000メートル以下である。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::元の形の長さの生成Error;

const 長さの上限: メートル = メートル::new(10000.0);

/// @proof @contract @external @purpose 元の形の長さとは、元の形の大きさ(箱の幅・円柱の半径・球の半径・平面の奥行きなど)に使う、0メートルより大きく10000メートル以下の長さのことである。作るときに範囲を検査する。
/// 上限は、形の頂点の位置が単精度浮動小数点数の範囲を超えないように置く。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 元の形の長さ(メートル);

impl M不変Data for 元の形の長さ {}
impl MValueObject for 元の形の長さ {}

impl 元の形の長さ {
    /// @contract @explain 長さが0メートルより大きく10000メートル以下であることを検査して作る。
    pub fn try_fromメートル(長さ: メートル) -> Result<Self, 元の形の長さの生成Error> {
        if 長さ > メートル::new(0.0) && 長さ <= 長さの上限 {
            Ok(Self(長さ))
        } else {
            Err(元の形の長さの生成Error::範囲の外 { 長さ })
        }
    }

    // @contract @explain 範囲内と分かっている値から作る。前提: 0メートルより大きく10000メートル以下である。形ごとの既定の大きさに使う。
    pub(crate) const fn from範囲内のメートル(長さ: メートル) -> Self {
        Self(長さ)
    }

    pub fn メートル(&self) -> メートル {
        self.0
    }
}
