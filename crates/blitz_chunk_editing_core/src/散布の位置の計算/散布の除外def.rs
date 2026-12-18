//! @contract 置かない範囲の境目と等しい距離にある候補は捨てない。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use crate::チャンクの北西の角から測った水平の位置;

/// @explain 散布の除外とは、散布の候補を捨てる範囲の1つのことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 散布の除外 {
    /// @explain 中心との水平の距離が半径より小さい範囲。
    円の内側 {
        中心: チャンクの北西の角から測った水平の位置, 半径: 大域メートル
    },
}

impl M不変Data for 散布の除外 {}
impl MValueObject for 散布の除外 {}

impl 散布の除外 {
    // @explain @coupled 候補がこの範囲の中にあるか。距離どうしはブラウザ版と同じく2乗で比べる。
    pub(crate) fn 候補を含むか(&self, 候補: チャンクの北西の角から測った水平の位置) -> bool {
        match self {
            Self::円の内側 { 中心, 半径 } => 候補.水平の距離の2乗(*中心) < 半径.値() * 半径.値(),
        }
    }
}
