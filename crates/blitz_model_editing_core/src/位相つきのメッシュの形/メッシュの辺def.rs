//! @explain メッシュの辺: 両端の頂点の番号の組。

use blitz_design::{MValueObject, M不変Data};

use crate::頂点の番号;

/// @explain @contract メッシュの辺とは、メッシュの面の角の列の隣り合う2つの頂点を結ぶ線のことである。両端の頂点の番号を、小さい方から順に置いた組で持ち、向きを持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct メッシュの辺 {
    小さい方の端: 頂点の番号,
    大きい方の端: 頂点の番号,
}

impl M不変Data for メッシュの辺 {}
impl MValueObject for メッシュの辺 {}

impl メッシュの辺 {
    /// @contract 隣り合う2つの頂点の番号から辺を作る。前提: 2つの番号が異なる(面が同じ頂点を2回使わないことを組み立て器が確認している)。
    pub(super) fn from隣り合う2つの頂点(一方: 頂点の番号, 他方: 頂点の番号) -> Self {
        assert!(一方 != 他方, "辺の両端は異なる頂点の番号でなければならない");
        if 一方 < 他方 {
            Self {
                小さい方の端: 一方, 大きい方の端: 他方
            }
        } else {
            Self {
                小さい方の端: 他方, 大きい方の端: 一方
            }
        }
    }

    pub fn 小さい方の端(&self) -> 頂点の番号 {
        self.小さい方の端
    }

    pub fn 大きい方の端(&self) -> 頂点の番号 {
        self.大きい方の端
    }
}
