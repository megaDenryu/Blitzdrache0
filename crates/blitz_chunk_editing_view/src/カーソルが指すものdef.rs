//! @purpose 当たりを調べる各道具へ、同じ描画で求めた光線とカーソル位置を渡す。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::ワールド;

use crate::{シーンビューの中の画素の位置, 倍精度の位置, 地面の上の点, 視線の光線};

/// @explain カーソルが指すものとは、カーソルのシーンビューの中の画素の位置と、カーソルを通る視線の光線と、その光線が最初に当たる地面の点(無ければ無い)と、カメラのワールドの位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct カーソルが指すもの {
    画素: シーンビューの中の画素の位置,
    光線: 視線の光線,
    地面の点: Option<地面の上の点>,
    カメラの位置: 倍精度の位置<ワールド>,
}

impl M不変Data for カーソルが指すもの {}
impl MValueObject for カーソルが指すもの {}

impl カーソルが指すもの {
    pub fn new(画素: シーンビューの中の画素の位置, 光線: 視線の光線, 地面の点: Option<地面の上の点>, カメラの位置: 倍精度の位置<ワールド>) -> Self {
        Self {
            画素, 光線, 地面の点, カメラの位置
        }
    }

    pub fn 画素(&self) -> シーンビューの中の画素の位置 {
        self.画素
    }

    pub fn 光線(&self) -> &視線の光線 {
        &self.光線
    }

    pub fn 地面の点(&self) -> Option<地面の上の点> {
        self.地面の点
    }

    pub fn カメラの位置(&self) -> 倍精度の位置<ワールド> {
        self.カメラの位置
    }
}
