//! @explain 平面の頂点の位置: 平面の頂点が、平面の中のどこにあるかを、x と z の0から1の既約分数で表した役。

use blitz_design::{MValueObject, M不変Data};

use crate::既約分数;

/// @explain 平面の頂点の位置とは、平面の1つの頂点の位置を、x(幅の向き)・z(奥行きの向き)ごとの、平面の中の0から1の既約分数の比で表したもののことである。大きさと分割数は含まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 平面の頂点の位置 {
    x: 既約分数,
    z: 既約分数,
}

impl M不変Data for 平面の頂点の位置 {}
impl MValueObject for 平面の頂点の位置 {}

impl 平面の頂点の位置 {
    pub fn from2軸の比(x: 既約分数, z: 既約分数) -> Self {
        Self { x, z }
    }

    /// @explain x(幅の向き)の比。
    pub fn x(&self) -> 既約分数 {
        self.x
    }

    /// @explain z(奥行きの向き)の比。
    pub fn z(&self) -> 既約分数 {
        self.z
    }

    // @explain 一方と他方が1つの軸だけで違い、自分が2つの軸のどちらでも、一方と他方の間(端を含む)にあるか。箱の頂点の位置と同じ規則である。
    pub(crate) fn 線分の上にあるか(&self, 一方: &Self, 他方: &Self) -> bool {
        let 軸ごとの比の組list = [(self.x, 一方.x, 他方.x), (self.z, 一方.z, 他方.z)];
        let 違う軸の数 = 軸ごとの比の組list.into_iter().filter(|(_, 一方の比, 他方の比)| 一方の比 != 他方の比).count();
        違う軸の数 == 1 && 軸ごとの比の組list.into_iter().all(|(自分の比, 一方の比, 他方の比)| 一方の比.min(他方の比) <= 自分の比 && 自分の比 <= 一方の比.max(他方の比))
    }
}
