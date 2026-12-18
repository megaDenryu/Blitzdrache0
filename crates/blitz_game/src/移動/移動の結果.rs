//! @explain 胴体の移動の結果: 胴体の移動が1刻みの終わりに答える、足元の大域位置・移動状態・移動の観測の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域ワールド位置;

use super::動き方::移動状態;
use super::観測::移動の観測結果;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 胴体の移動の結果 {
    足元: 大域ワールド位置,
    移動状態: 移動状態,
    観測: 移動の観測結果,
}

impl M不変Data for 胴体の移動の結果 {}
impl MValueObject for 胴体の移動の結果 {}

impl 胴体の移動の結果 {
    pub(crate) fn new(足元: 大域ワールド位置, 移動状態: 移動状態, 観測: 移動の観測結果) -> Self {
        Self { 足元, 移動状態, 観測 }
    }

    pub fn 足元(&self) -> 大域ワールド位置 {
        self.足元
    }

    pub fn 移動状態(&self) -> 移動状態 {
        self.移動状態
    }

    pub fn 観測(&self) -> 移動の観測結果 {
        self.観測
    }
}
