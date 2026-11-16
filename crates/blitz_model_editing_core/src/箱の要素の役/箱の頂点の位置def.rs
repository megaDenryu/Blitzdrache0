//! 箱の頂点の位置: 箱の頂点が、箱の中のどこにあるかを、各軸の0から1の既約分数で表した役。

use blitz_design::{MValueObject, M不変Data};

use crate::既約分数;

/// 箱の頂点の位置とは、箱の1つの頂点の位置を、x(幅の向き)・y(高さの向き)・z(奥行きの向き)ごとの、箱の中の0から1の既約分数の比で表したもののことである。大きさと分割数は含まない。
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
    /// x・y・z の順の比から、箱の頂点の位置を作る。各軸の比は既約分数なので、0以上1以下である。
    pub fn from三軸の比(x: 既約分数, y: 既約分数, z: 既約分数) -> Self {
        Self { x, y, z }
    }

    /// x(幅の向き)の比。
    pub fn x(&self) -> 既約分数 {
        self.x
    }

    /// y(高さの向き)の比。
    pub fn y(&self) -> 既約分数 {
        self.y
    }

    /// z(奥行きの向き)の比。
    pub fn z(&self) -> 既約分数 {
        self.z
    }
}
