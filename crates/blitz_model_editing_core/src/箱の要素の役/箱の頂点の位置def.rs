//! @explain 箱の頂点の位置: 箱の頂点が、箱の中のどこにあるかを、各軸の0から1の既約分数で表した役。

use blitz_design::{MValueObject, M不変Data};

use crate::既約分数;

/// @explain @contract 箱の頂点の位置とは、箱の1つの頂点の位置を、x(幅の向き)・y(高さの向き)・z(奥行きの向き)ごとの、箱の中の0から1の既約分数の比で表したもののことである。大きさと分割数は含まない。
/// 各軸の比が0以上1以下であることは、既約分数の型が保証する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 箱の頂点の位置 {
    x: 既約分数,
    y: 既約分数,
    z: 既約分数,
}

impl M不変Data for 箱の頂点の位置 {}
impl MValueObject for 箱の頂点の位置 {}

impl 箱の頂点の位置 {
    /// @explain @contract x・y・z の順の比から、箱の頂点の位置を作る。各軸の比は既約分数なので、0以上1以下である。
    pub fn from3軸の比(x: 既約分数, y: 既約分数, z: 既約分数) -> Self {
        Self { x, y, z }
    }

    /// @explain x(幅の向き)の比。
    pub fn x(&self) -> 既約分数 {
        self.x
    }

    /// @explain y(高さの向き)の比。
    pub fn y(&self) -> 既約分数 {
        self.y
    }

    /// @explain z(奥行きの向き)の比。
    pub fn z(&self) -> 既約分数 {
        self.z
    }

    // @explain 一方と他方が1つの軸だけで違い、自分が3つの軸のどれでも、一方と他方の間(端を含む)にあるか。一方と他方の値が同じ軸では、両端の間は1点だけになり、自分もその点に等しいことになる。
    pub(crate) fn 線分の上にあるか(&self, 一方: &Self, 他方: &Self) -> bool {
        let 軸ごとの比の組list = [(self.x, 一方.x, 他方.x), (self.y, 一方.y, 他方.y), (self.z, 一方.z, 他方.z)];
        let 違う軸の数 = 軸ごとの比の組list.into_iter().filter(|(_, 一方の比, 他方の比)| 一方の比 != 他方の比).count();
        違う軸の数 == 1 && 軸ごとの比の組list.into_iter().all(|(自分の比, 一方の比, 他方の比)| 一方の比.min(他方の比) <= 自分の比 && 自分の比 <= 一方の比.max(他方の比))
    }
}
