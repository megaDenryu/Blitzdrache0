//! 散布の最小間隔: 散布の個体どうしが少なくとも離れる距離。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 散布の最小間隔とは、散布の個体どうしが少なくとも離れる距離のことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 散布の最小間隔(メートル);

impl M不変Data for 散布の最小間隔 {}
impl MValueObject for 散布の最小間隔 {}

impl 散布の最小間隔 {
    /// 長さが正の有限値であることを確かめて作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 散布の最小間隔の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(散布の最小間隔の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// 最小間隔の長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }
}

/// 散布の最小間隔の失敗とは、渡した長さが散布の最小間隔として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 散布の最小間隔の生成Error {
    /// 最小間隔が0以下か有限でない。
    #[error("散布の最小間隔{長さ:?}が正の有限値でない")]
    正の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変Data for 散布の最小間隔の生成Error {}
impl MValueObject for 散布の最小間隔の生成Error {}
