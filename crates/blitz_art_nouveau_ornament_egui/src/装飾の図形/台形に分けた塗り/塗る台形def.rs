//! 塗る台形。

use blitz_art_nouveau_ornament::幾何::点;
use blitz_design::{MValueObject, M不変Data};

use super::{三角形, 図形の頂点, 横の範囲, 水平でない辺, 画素の倍率, 縁のぼかし, 高さの区間};

// 塗る台形とは、1つの高さの区間の中で巻き数が0でない(塗る)所のうち、左と右を2本の水平でない辺に挟まれた1つの台形のことである。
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

    // 台形の上の端の横の範囲。
    pub(super) fn calc上の横の範囲(&self) -> 横の範囲 {
        横の範囲::from台形の高さ(self, self.高さの区間.上())
    }

    // 台形の下の端の横の範囲。
    pub(super) fn calc下の横の範囲(&self) -> 横の範囲 {
        横の範囲::from台形の高さ(self, self.高さの区間.下())
    }

    // 台形を塗る2つの三角形。
    pub(super) fn calc三角形List(&self) -> [三角形; 2] {
        let [左上, 右上, 右下, 左下] = self.calc角の点List().map(図形の頂点::from内側の点);
        [[左上, 右上, 右下], [左上, 右下, 左下]]
    }

    // 左の辺の外(左)と右の辺の外(右)に付ける縁のぼかしの三角形。
    pub(super) fn calc左右のぼかしの三角形List(&self, 画素の倍率: &画素の倍率) -> [三角形; 4] {
        let [左上, 右上, 右下, 左下] = self.calc角の点List();
        let 幅 = 画素の倍率.calc縁のぼかしの幅();
        let [甲, 乙] = 縁のぼかし::calcぼかしの三角形List(左上, 左下, self.左の辺.calc左を向く法線() * 幅);
        let [丙, 丁] = 縁のぼかし::calcぼかしの三角形List(右上, 右下, self.右の辺.calc左を向く法線() * -幅);
        [甲, 乙, 丙, 丁]
    }

    // 左上・右上・右下・左下の順の4つの角の点。
    fn calc角の点List(&self) -> [点; 4] {
        let (上, 下) = (self.高さの区間.上(), self.高さの区間.下());
        [
            点::new(self.左の辺.calc横の位置(上), 上),
            点::new(self.右の辺.calc横の位置(上), 上),
            点::new(self.右の辺.calc横の位置(下), 下),
            点::new(self.左の辺.calc横の位置(下), 下),
        ]
    }
}
