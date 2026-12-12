//! 正の時間差。0より大きい時間差であり、ループする動きの長さのように、割る側に使う時間差を、0以下で渡せない型にする。

use blitz_design::{MValueObject, M不変Data};

use crate::タイムラインの時間差;

/// 正の時間差とは、0より大きいタイムラインの時間差のことである。不変条件は、フリックの個数が1以上であることである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 正の時間差(タイムラインの時間差);

impl M不変Data for 正の時間差 {}
impl MValueObject for 正の時間差 {}

impl 正の時間差 {
    /// 時間差から作る。0以下なら断る。
    pub fn try_from時間差(時間差: タイムラインの時間差) -> Result<Self, 正の時間差の生成Error> {
        if 時間差.フリック数() <= 0 {
            return Err(正の時間差の生成Error::正でない { 時間差 });
        }
        Ok(Self(時間差))
    }

    /// 時間差として読む。
    pub const fn 時間差(self) -> タイムラインの時間差 {
        self.0
    }
}

/// 正の時間差の生成Errorとは、渡した時間差が0より大きくなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 正の時間差の生成Error {
    /// 時間差が0以下である。
    #[error("時間差({時間差:?})が0より大きくない")]
    正でない {
        /// 渡した時間差。
        時間差: タイムラインの時間差,
    },
}

impl M不変Data for 正の時間差の生成Error {}
impl MValueObject for 正の時間差の生成Error {}
