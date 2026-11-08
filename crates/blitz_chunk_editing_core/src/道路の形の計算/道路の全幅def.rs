//! 道路の全幅: 道路の路面の左端から右端までの幅。道路のメッシュ・切土盛土・泥の焼き直しが使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

/// 道路の全幅とは、道路の路面の左端から右端までの幅のことであり、正の有限値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 道路の全幅(メートル);

impl M不変Data for 道路の全幅 {}
impl MValueObject for 道路の全幅 {}

impl 道路の全幅 {
    /// 長さが正の有限値であることを確かめて作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 道路の全幅の生成Error> {
        if !長さ.値().is_finite() || 長さ.値() <= 0.0 {
            return Err(道路の全幅の生成Error::正の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// 全幅の長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }

    // 路面の半幅(全幅の半分)を倍精度で求める。
    pub(crate) fn 半幅(&self) -> 大域メートル {
        大域メートル::new(大域メートル::fromメートル(self.0).値() * 0.5)
    }
}

/// 道路の全幅の失敗とは、渡した長さが道路の全幅として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 道路の全幅の生成Error {
    /// 全幅が0以下か有限でない。
    #[error("道路の全幅{長さ:?}が正の有限値でない")]
    正の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変Data for 道路の全幅の生成Error {}
impl MValueObject for 道路の全幅の生成Error {}
