//! @explain 倍精度の変位: 2つの位置を結ぶ量を倍精度で持つ値。足し引き・倍・内積・外積と、向きへの正規化を持つ。

use std::fmt;
use std::marker::PhantomData;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 空間};

use super::{倍精度の向き, 成分の3つ組};

/// @proof 倍精度の変位とは、空間種の座標系で測った、長さと向きを持つ量の倍精度のx・y・z(メートル)のことである。
#[repr(transparent)]
pub struct 倍精度の変位<空間種> {
    成分: 成分の3つ組,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> M不変Data for 倍精度の変位<空間種> {}
impl<空間種: 空間> MValueObject for 倍精度の変位<空間種> {}

impl<空間種: 空間> 倍精度の変位<空間種> {
    pub(super) const fn from成分(成分: 成分の3つ組) -> Self {
        Self { 成分, _空間: PhantomData }
    }

    pub(super) fn 成分(self) -> 成分の3つ組 {
        self.成分
    }

    /// @explain 東(Xの正)と上(Yの正)と南(Zの正)へ測った長さ(メートル)から作る。
    pub fn from東と上と南(東: f64, 上: f64, 南: f64) -> Self {
        Self::from成分(成分の3つ組::new(東, 上, 南))
    }

    #[must_use]
    pub fn 足す(self, 相手: Self) -> Self {
        Self::from成分(self.成分.足す(相手.成分))
    }

    #[must_use]
    pub fn 倍にする(self, 倍率: f64) -> Self {
        Self::from成分(self.成分.倍にする(倍率))
    }

    /// @explain 内積(平方メートル)。
    pub fn 内積(self, 相手: Self) -> f64 {
        self.成分.内積(相手.成分)
    }

    /// @explain @contract 外積。右手系であり、東と真上の外積は北(Zの負)を向く。
    #[must_use]
    pub fn 外積(self, 相手: Self) -> Self {
        Self::from成分(self.成分.外積(相手.成分))
    }

    /// @explain 長さ(メートル)。
    pub fn 長さ(self) -> f64 {
        self.内積(self).sqrt()
    }

    /// @explain @contract 同じ向きの長さ1の向き。長さが0か有限でない変位は向きを持たないため、無い。
    pub fn 正規化する(self) -> Option<倍精度の向き<空間種>> {
        let 長さ = self.長さ();
        (長さ.is_finite() && 長さ > 0.0).then(|| 倍精度の向き::from長さ1の成分(self.成分.倍にする(1.0 / 長さ)))
    }

    /// @explain 単精度のメートルへ狭めたx・y・z。単精度の範囲を外れる成分があれば無い。カメラの注視点をずらす境界へ渡すために使う。
    pub fn toメートルの成分(self) -> Option<[メートル; 3]> {
        Some(self.成分.to単精度()?.map(メートル::new))
    }

    /// @explain 東(Xの正)へ測った長さ(メートル)。
    pub fn 東へ測った長さ(self) -> f64 {
        self.成分.x()
    }

    /// @explain 南(Zの正)へ測った長さ(メートル)。
    pub fn 南へ測った長さ(self) -> f64 {
        self.成分.z()
    }
}

// @purpose 手動で実装する理由: 幻影型の空間種に Clone・PartialEq・Debug の境界を求めないためである(blitz_math の 変換 と同じ)。
impl<空間種> Clone for 倍精度の変位<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 倍精度の変位<空間種> {}

impl<空間種> PartialEq for 倍精度の変位<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.成分 == 相手.成分
    }
}

impl<空間種> fmt::Debug for 倍精度の変位<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("倍精度の変位").field(&self.成分).finish()
    }
}
