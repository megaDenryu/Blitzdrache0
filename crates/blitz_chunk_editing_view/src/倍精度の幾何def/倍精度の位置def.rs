//! 倍精度の位置: 空間の中の点を倍精度で持つ値。位置から位置を引くと変位になり、位置へ変位を足すと位置になる。
//! ワールドの位置とローカルの位置(チャンクの北西の角を原点とする局所の位置)の行き来は、原点を名指すメソッドだけが行う。

use std::fmt;
use std::marker::PhantomData;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, ローカル, ワールド, 位置, 大域メートル, 大域ワールド位置, 空間};

use super::{三つの成分, 倍精度の変位};

/// 倍精度の位置とは、空間種の座標系で測った点の、倍精度のx・y・z(メートル)のことである。
#[repr(transparent)]
pub struct 倍精度の位置<空間種> {
    成分: 三つの成分,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> M不変Data for 倍精度の位置<空間種> {}
impl<空間種: 空間> MValueObject for 倍精度の位置<空間種> {}

impl<空間種: 空間> 倍精度の位置<空間種> {
    pub(super) const fn from成分(成分: 三つの成分) -> Self {
        Self { 成分, _空間: PhantomData }
    }

    /// 単精度の位置を倍精度へ広げる。
    pub fn from単精度の位置(位置: 位置<空間種>) -> Self {
        Self::from成分(三つの成分::new(f64::from(位置.x().値()), f64::from(位置.y().値()), f64::from(位置.z().値())))
    }

    /// 相手の位置からこの位置へ向かう変位。
    pub fn 引く(self, 相手: Self) -> 倍精度の変位<空間種> {
        倍精度の変位::from成分(self.成分.引く(相手.成分))
    }

    /// 変位だけ動かした位置。
    #[must_use]
    pub fn 変位を足す(self, 変位: 倍精度の変位<空間種>) -> Self {
        Self::from成分(self.成分.足す(変位.成分()))
    }

    /// 単精度へ狭めた位置。単精度の範囲を外れる成分があれば無い。
    pub fn 単精度の位置へ狭める(self) -> Option<位置<空間種>> {
        let [x, y, z] = self.成分.単精度へ狭める()?;
        Some(位置::new(メートル::new(x), メートル::new(y), メートル::new(z)))
    }

    /// 高さ(Yの成分、メートル)。
    pub fn 高さ(self) -> f64 {
        self.成分.y()
    }
}

impl 倍精度の位置<ローカル> {
    /// 焼いたメッシュの頂点の位置(チャンクの北西の角からの局所の位置、メートル)から作る。
    pub fn fromメッシュの頂点の位置(頂点の位置: [f32; 3]) -> Self {
        Self::from成分(三つの成分::new(f64::from(頂点の位置[0]), f64::from(頂点の位置[1]), f64::from(頂点の位置[2])))
    }

    /// 原点のワールドの位置に置いたときの、ワールドの位置。
    pub fn 原点に置いたワールドの位置(self, 原点: 倍精度の位置<ワールド>) -> 倍精度の位置<ワールド> {
        倍精度の位置::from成分(self.成分.足す(原点.成分))
    }

    /// メッシュの頂点の位置へ狭めた3つの座標。単精度の範囲を外れる成分があれば無い。
    pub fn メッシュの頂点の位置へ狭める(self) -> Option<[f32; 3]> {
        self.成分.単精度へ狭める()
    }
}

impl 倍精度の位置<ワールド> {
    /// 原点のワールドの位置から測った、ローカルの位置。チャンクの北西の角を原点に渡すと、焼いたメッシュの頂点と同じ置き方になる。
    pub fn 原点から測った局所の位置(self, 原点: Self) -> 倍精度の位置<ローカル> {
        倍精度の位置::from成分(self.成分.引く(原点.成分))
    }

    /// 大域ワールド位置へ写した位置。エディターは大域ずらし量を原点に置くため、ワールドの位置の成分がそのまま大域の成分になる。重ね描きの頂点へ渡すときに使う。
    pub fn to大域ワールド位置(self) -> 大域ワールド位置 {
        大域ワールド位置::new(大域メートル::new(self.成分.x()), 大域メートル::new(self.成分.y()), 大域メートル::new(self.成分.z()))
    }
}

// 手動で実装する理由: 幻影型の空間種に Clone・PartialEq・Debug の境界を求めないためである(blitz_math の 変換 と同じ)。
impl<空間種> Clone for 倍精度の位置<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 倍精度の位置<空間種> {}

impl<空間種> PartialEq for 倍精度の位置<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.成分 == 相手.成分
    }
}

impl<空間種> fmt::Debug for 倍精度の位置<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("倍精度の位置").field(&self.成分).finish()
    }
}
