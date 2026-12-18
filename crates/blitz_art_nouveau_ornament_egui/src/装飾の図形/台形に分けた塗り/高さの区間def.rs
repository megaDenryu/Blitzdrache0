//! @explain 高さの区間。

use blitz_design::{MValueObject, M不変Data};

// @explain 高さの区間とは、塗る領域を水平に切り分けた、上の高さから下の高さまでの間のことである。
// 区切る高さは輪郭の点の y と辺の交わる点の y なので、区間の中では辺の端も交わりも無く、辺の左右の順が上から下まで変わらない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 高さの区間 {
    上: f64,
    下: f64,
}

impl M不変Data for 高さの区間 {}
impl MValueObject for 高さの区間 {}

impl 高さの区間 {
    // @explain 区切る高さの列の、隣り合う2つ(上から順)から作る。
    pub(super) const fn from上から順の2つの高さ([上, 下]: [f64; 2]) -> Self {
        Self { 上, 下 }
    }

    pub(super) const fn 上(&self) -> f64 {
        self.上
    }

    pub(super) const fn 下(&self) -> f64 {
        self.下
    }

    // @explain 区間の真ん中の高さ。辺の左右の順は、この高さで並べて決める。
    pub(super) fn calc真ん中(&self) -> f64 {
        (self.上 + self.下) / 2.0
    }
}
