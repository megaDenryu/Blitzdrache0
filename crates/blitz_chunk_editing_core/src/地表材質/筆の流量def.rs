//! 材質の筆が1回の押し当てで中心に足す重みの割合。
//! 倍精度で持つのは、ブラウザ版が流量を倍精度のまま `floor(減衰 × 255)` へ通すためである。0.4 のような値を単精度へ丸めると、切り捨ての境目の格子点で加算値が1変わりうる。

use blitz_design::{MValueObject, M不変Data};

/// 筆の流量とは、材質の筆の1回の押し当てが中心の格子点へ足す重みの、255に対する割合のことであり、0より大きく1以下である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 筆の流量(f64);

impl M不変Data for 筆の流量 {}
impl MValueObject for 筆の流量 {}

impl 筆の流量 {
    /// 割合が0より大きく1以下であることを確かめて筆の流量を作る。
    pub fn try_new(割合: f64) -> Result<Self, 筆の流量の生成Error> {
        if !(割合 > 0.0 && 割合 <= 1.0) {
            return Err(筆の流量の生成Error::割合が0より大きく1以下でない { 割合 });
        }
        Ok(Self(割合))
    }

    /// 255に対する割合。
    pub fn 割合(&self) -> f64 {
        self.0
    }
}

/// 筆の流量の失敗とは、渡した割合が筆の流量として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 筆の流量の生成Error {
    /// 割合が0以下か1より大きいか、有限でない。
    #[error("筆の流量{割合}が0より大きく1以下でない")]
    割合が0より大きく1以下でない {
        /// 渡した割合。
        割合: f64,
    },
}

impl M不変Data for 筆の流量の生成Error {}
impl MValueObject for 筆の流量の生成Error {}
