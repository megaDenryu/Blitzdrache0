//! ブラシの輪の三角形: ブラシの範囲の輪を成す三角形1つの、ワールドの3つの頂点と、円環か塗り円かの区別。
//! 工程: 形。輪を成す三角形1つの幾何である。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::ワールド;

use crate::ブラシの輪の部分;
use crate::倍精度の位置;

/// ブラシの輪の三角形とは、ブラシの範囲の輪を成す三角形1つの、倍精度のワールドの3つの頂点の位置と、その三角形が輪のどの部分かの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ブラシの輪の三角形 {
    頂点: [倍精度の位置<ワールド>; 3],
    部分: ブラシの輪の部分,
}

impl M不変Data for ブラシの輪の三角形 {}
impl MValueObject for ブラシの輪の三角形 {}

impl ブラシの輪の三角形 {
    /// 3つの頂点の位置と部分から作る。頂点が1つでも置けていなければ無い(置けない標本を角に持つ三角形は、輪へ出さない)。
    pub(crate) fn from置けた頂点(部分: ブラシの輪の部分, 頂点: [Option<倍精度の位置<ワールド>>; 3]) -> Option<Self> {
        let [Some(一), Some(二), Some(三)] = 頂点 else {
            return None;
        };
        Some(Self { 頂点: [一, 二, 三], 部分 })
    }

    /// 3つの頂点のワールドの位置。
    pub fn 頂点(&self) -> [倍精度の位置<ワールド>; 3] {
        self.頂点
    }

    /// 輪のどの部分か。
    pub fn 部分(&self) -> ブラシの輪の部分 {
        self.部分
    }
}
