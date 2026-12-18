//! @explain 球のマス目: 球の表面を経度と緯度で分けた1つのマス目。経度の区間と緯度の区間で決まる。

use blitz_design::{MValueObject, M不変Data};

use crate::{周の比, 既約分数の区間, 球の頂点の位置};

/// @explain @contract 球のマス目とは、球の表面の、経度の区間(一周を1とした [k/N, (k+1)/N])と緯度の区間(南の極を0・北の極を1とした区間)の組のことである。
/// 経度の区間は、最後のマス目も終わりを1のまま持つ(0へ戻さない)。極に触れるマス目(緯度の区間の始まりが0か終わりが1)は三角形であり、ほかは四角形である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 球のマス目 {
    経度の区間: 既約分数の区間,
    緯度の区間: 既約分数の区間,
}

impl M不変Data for 球のマス目 {}
impl MValueObject for 球のマス目 {}

impl 球のマス目 {
    pub fn from経度の区間と緯度の区間(経度の区間: 既約分数の区間, 緯度の区間: 既約分数の区間) -> Self {
        Self { 経度の区間, 緯度の区間 }
    }

    pub fn 経度の区間(&self) -> 既約分数の区間 {
        self.経度の区間
    }

    pub fn 緯度の区間(&self) -> 既約分数の区間 {
        self.緯度の区間
    }

    // @explain 他のマス目の2つの区間が、どちらも自分の区間の中(端を含む)にあるか。自分と等しいマス目も含む。
    pub(crate) fn 含むか(&self, 他: &Self) -> bool {
        self.経度の区間.含むか(他.経度の区間) && self.緯度の区間.含むか(他.緯度の区間)
    }

    // @explain @contract マス目の角の位置。面を外から見て反時計回り(経度の始まりの南・経度の終わりの南・経度の終わりの北・経度の始まりの北)に並べ、極に触れる側の2つの角は1つの極にまとめる。
    pub(crate) fn 角の位置list(&self) -> Vec<球の頂点の位置> {
        let (経度の始まり, 経度の終わり) = (周の比::from既約分数(self.経度の区間.始まり()), 周の比::from既約分数(self.経度の区間.終わり()));
        let (南, 北) = (self.緯度の区間.始まり(), self.緯度の区間.終わり());
        let 角list = [(経度の始まり, 南), (経度の終わり, 南), (経度の終わり, 北), (経度の始まり, 北)].map(|(経度, 緯度)| 球の頂点の位置::from経度と緯度(経度, 緯度));
        let mut 位置list: Vec<球の頂点の位置> = Vec::with_capacity(4);
        for 位置 in 角list {
            if 位置list.last() != Some(&位置) && 位置list.first() != Some(&位置) {
                位置list.push(位置);
            }
        }
        位置list
    }
}
