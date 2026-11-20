//! 三角形の最近点までの距離と、その点の重心座標。

use blitz_design::{MValueObject, M不変Data};

use super::三角形の重心座標def::三角形の重心座標;
use super::写し直しの距離def::写し直しの距離;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 最近点の重心座標 {
    距離: 写し直しの距離,
    重心座標: 三角形の重心座標,
}

impl M不変Data for 最近点の重心座標 {}
impl MValueObject for 最近点の重心座標 {}

impl 最近点の重心座標 {
    pub(super) fn from距離と重心座標(距離: 写し直しの距離, 重心座標: 三角形の重心座標) -> Self {
        Self { 距離, 重心座標 }
    }

    pub(super) fn 距離(&self) -> 写し直しの距離 {
        self.距離
    }

    pub(super) fn 重みlist(&self) -> [f32; 3] {
        [self.重心座標.第1の重み(), self.重心座標.第2の重み(), self.重心座標.第3の重み()]
    }
}
