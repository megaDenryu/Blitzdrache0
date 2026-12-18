//! @explain 塗る台形。

use blitz_art_nouveau_ornament::幾何::点;
use blitz_design::{MValueObject, M不変Data};

use super::{ぼかしを付けた台形, 横の範囲, 水平でない辺, 画素の倍率, 高さの区間};

// @explain 塗る台形とは、1つの高さの区間の中で巻き数が0でない(塗る)所のうち、左と右を2本の水平でない辺に挟まれた1つの台形のことである。
// 左と右の辺は輪郭の境目なので、その外に縁のぼかしを付ける。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 塗る台形 {
    左の辺: 水平でない辺,
    右の辺: 水平でない辺,
    高さの区間: 高さの区間,
}

impl M不変Data for 塗る台形 {}
impl MValueObject for 塗る台形 {}

impl 塗る台形 {
    pub(super) const fn from左右の辺と高さの区間(左の辺: 水平でない辺, 右の辺: 水平でない辺, 高さの区間: 高さの区間) -> Self {
        Self { 左の辺, 右の辺, 高さの区間 }
    }

    pub(super) const fn 左の辺(&self) -> &水平でない辺 {
        &self.左の辺
    }

    pub(super) const fn 右の辺(&self) -> &水平でない辺 {
        &self.右の辺
    }

    // @explain 台形の上の端の横の範囲。
    pub(super) fn calc上の横の範囲(&self) -> 横の範囲 {
        横の範囲::from台形の高さ(self, self.高さの区間.上())
    }

    // @explain 台形の下の端の横の範囲。
    pub(super) fn calc下の横の範囲(&self) -> 横の範囲 {
        横の範囲::from台形の高さ(self, self.高さの区間.下())
    }

    // @explain 左右の辺が相手と同じか。同じなら、上下に続く2つの台形を1つの台形につなげる。
    pub(super) fn 同じ辺か(&self, 相手: &塗る台形) -> bool {
        self.左の辺 == 相手.左の辺 && self.右の辺 == 相手.右の辺
    }

    // @explain 高さの区間の下を、すぐ下に続く台形の下の高さまで延ばした台形。
    #[must_use]
    pub(super) const fn with下へ延ばした区間(&self, 続く台形: &塗る台形) -> Self {
        Self {
            高さの区間: 高さの区間::from上から順の2つの高さ([self.高さの区間.上(), 続く台形.高さの区間.下()]),
            ..*self
        }
    }

    // @explain 台形に、左の辺の外(左)と右の辺の外(右)の縁のぼかしを付けた形。
    pub(super) fn toぼかしを付けた台形(&self, 画素の倍率: &画素の倍率) -> ぼかしを付けた台形 {
        let 幅 = 画素の倍率.calc縁のぼかしの幅();
        ぼかしを付けた台形::from角listとずれ(self.calc角の点list(), self.左の辺.calc左を向く法線() * 幅, self.右の辺.calc左を向く法線() * -幅)
    }

    // @explain 左上・右上・右下・左下の順の4つの角の点。
    fn calc角の点list(&self) -> [点; 4] {
        let (上, 下) = (self.高さの区間.上(), self.高さの区間.下());
        [
            点::from座標(self.左の辺.calc横の位置(上), 上),
            点::from座標(self.右の辺.calc横の位置(上), 上),
            点::from座標(self.右の辺.calc横の位置(下), 下),
            点::from座標(self.左の辺.calc横の位置(下), 下),
        ]
    }
}
