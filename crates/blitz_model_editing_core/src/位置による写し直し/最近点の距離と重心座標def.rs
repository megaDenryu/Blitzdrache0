//! @explain 三角形の最近点までの距離の2乗と、その点の重心座標。

use blitz_design::{MValueObject, M不変Data};

use super::三角形の重心座標def::三角形の重心座標;
use super::距離の2乗def::距離の2乗;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 最近点の距離と重心座標 {
    距離の2乗: 距離の2乗,
    重心座標: 三角形の重心座標,
}

impl M不変Data for 最近点の距離と重心座標 {}
impl MValueObject for 最近点の距離と重心座標 {}

impl 最近点の距離と重心座標 {
    pub(super) fn from距離の2乗と重心座標(距離の2乗: 距離の2乗, 重心座標: 三角形の重心座標) -> Self {
        Self { 距離の2乗, 重心座標 }
    }

    pub(super) fn 距離の2乗(&self) -> 距離の2乗 {
        self.距離の2乗
    }

    pub(super) fn 重心座標(&self) -> 三角形の重心座標 {
        self.重心座標
    }
}
