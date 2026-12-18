//! @explain @purpose 影響半径: ブラシとつかんで引く操作が、中心から離れた点へどこまで届くかを表す、正の有限の長さ。
//! ブラシとつかんで引く操作が同じ減衰の式(`減衰の形`)と同じ語を使うため、画面を知らない層3に置く。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

use crate::影響半径の生成error::影響半径の生成Error;

/// @explain @contract 影響半径とは、ブラシやつかんで引く操作の中心から、その操作が届く距離の上限のことであり、正の有限のメートルである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 影響半径(メートル);

impl M不変Data for 影響半径 {}
impl MValueObject for 影響半径 {}

impl 影響半径 {
    /// @explain 長さが正の有限値であることを確認して影響半径を作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 影響半径の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(影響半径の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    pub fn 長さ(&self) -> メートル {
        self.0
    }

    /// @explain 中心からの距離が影響半径の中か。距離が0以上で半径より短ければ中であり、半径以上か、負か、非数なら外である。
    pub fn 含むか(&self, 中心からの距離: 大域メートル) -> bool {
        (0.0..f64::from(self.0.値())).contains(&中心からの距離.値())
    }
}
