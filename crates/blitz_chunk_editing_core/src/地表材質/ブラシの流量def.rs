//! @purpose @contract @coupled 材質のブラシが1回の押し当てで中心に足す重みの割合。
//! 倍精度で持つのは、ブラウザ版が流量を倍精度のまま `floor(減衰 × 255)` へ通すためである。0.4 のような値を単精度へ丸めると、切り捨ての境目の格子点で加算値が1変わりうる。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract ブラシの流量とは、材質のブラシの1回の押し当てが中心の格子点へ足す重みの、255に対する割合のことであり、0より大きく1以下である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ブラシの流量(f64);

impl M不変Data for ブラシの流量 {}
impl MValueObject for ブラシの流量 {}

impl ブラシの流量 {
    /// @explain @contract 割合が0より大きく1以下であることを検査してブラシの流量を作る。
    pub fn try_new(割合: f64) -> Result<Self, ブラシの流量の生成Error> {
        if !(割合 > 0.0 && 割合 <= 1.0) {
            return Err(ブラシの流量の生成Error::割合が0より大きく1以下でない { 割合 });
        }
        Ok(Self(割合))
    }

    /// @explain 255に対する割合。
    pub fn 割合(&self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum ブラシの流量の生成Error {
    /// @contract 割合が0以下か1より大きいか、有限でない。
    #[error("ブラシの流量{割合}が0より大きく1以下でない")]
    割合が0より大きく1以下でない {
        割合: f64,
    },
}

impl M不変Data for ブラシの流量の生成Error {}
impl MValueObject for ブラシの流量の生成Error {}
