//! UVの線分: UV の2つの位置を結ぶ線分。
//! 平面図は面の辺を線分で描く。同じ2つの位置を結ぶ線分は、向きが違っても1回だけ描くため、向きを揃えた線分を作れるようにする(`uvの重なりの除去`)。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::UVの位置;

/// UVの線分とは、UV の始点の位置から終点の位置までを結ぶ線分のことである。始点と終点が同じ位置のものも許す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct UVの線分 {
    始点: UVの位置,
    終点: UVの位置,
}

impl M不変Data for UVの線分 {}
impl MValueObject for UVの線分 {}

impl UVの線分 {
    /// 始点の位置と終点の位置から作る。
    pub(crate) fn new(始点: UVの位置, 終点: UVの位置) -> Self {
        Self { 始点, 終点 }
    }

    /// 始点の位置。
    pub(crate) fn 始点(&self) -> UVの位置 {
        self.始点
    }

    /// 終点の位置。
    pub(crate) fn 終点(&self) -> UVの位置 {
        self.終点
    }

    /// 向きを揃えた線分。u が小さい方の端を始点にし、u が等しければ v が小さい方の端を始点にする。向きが逆の線分と同じ値になる。
    pub(crate) fn calc向きを揃えた線分(&self) -> Self {
        if (self.始点.u(), self.始点.v()) <= (self.終点.u(), self.終点.v()) {
            *self
        } else {
            Self::new(self.終点, self.始点)
        }
    }
}
