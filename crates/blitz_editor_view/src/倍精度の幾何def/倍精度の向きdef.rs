//! @explain @contract 倍精度の向き: 長さ1の向きを倍精度で持つ値。視線の光線の向きと、カメラの画面の前・右・上が使う。
//! 作る関数は、変位の正規化と、単精度の方向の広げと、鉛直の2つの定数と、座標軸の正の向きだけである。長さ1を不変条件として保つためである。

use std::fmt;
use std::marker::PhantomData;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::{方向, 空間};

use super::{倍精度の変位, 成分の3つ組};

/// @proof 倍精度の向きとは、空間種の座標系で測った長さ1の向きの、倍精度のx・y・zのことである。
#[repr(transparent)]
pub struct 倍精度の向き<空間種> {
    成分: 成分の3つ組,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> M不変Data for 倍精度の向き<空間種> {}
impl<空間種: 空間> MValueObject for 倍精度の向き<空間種> {}

impl<空間種: 空間> 倍精度の向き<空間種> {
    // @contract 前提: 成分の長さは1である。
    pub(super) const fn from長さ1の成分(成分: 成分の3つ組) -> Self {
        Self { 成分, _空間: PhantomData }
    }

    pub const fn 真上() -> Self {
        Self::from長さ1の成分(成分の3つ組::new(0.0, 1.0, 0.0))
    }

    pub const fn 真下() -> Self {
        Self::from長さ1の成分(成分の3つ組::new(0.0, -1.0, 0.0))
    }

    /// @contract 座標軸の正の向き。x は東、y は上、z は南である。
    pub const fn from座標軸の正の向き(軸: 座標軸) -> Self {
        Self::from長さ1の成分(match 軸 {
            座標軸::X => 成分の3つ組::new(1.0, 0.0, 0.0),
            座標軸::Y => 成分の3つ組::new(0.0, 1.0, 0.0),
            座標軸::Z => 成分の3つ組::new(0.0, 0.0, 1.0),
        })
    }

    /// @explain 単精度の方向を倍精度へ広げ、長さ1へ正規化し直す。正規化できなければ無い。
    pub fn from単精度の方向(方向: 方向<空間種>) -> Option<Self> {
        倍精度の変位::from成分(成分の3つ組::new(f64::from(方向.x()), f64::from(方向.y()), f64::from(方向.z()))).正規化する()
    }

    /// @explain 長さ1の変位。外積と内積を変位の計算へ渡すために使う。
    pub fn 長さ1の変位(self) -> 倍精度の変位<空間種> {
        倍精度の変位::from成分(self.成分)
    }

    /// @explain この向きへ距離(メートル)だけ進む変位。距離が負なら逆へ進む。
    pub fn 距離だけ進む変位(self, 距離: f64) -> 倍精度の変位<空間種> {
        倍精度の変位::from成分(self.成分.倍にする(距離))
    }

    pub fn 外積(self, 相手: Self) -> 倍精度の変位<空間種> {
        self.長さ1の変位().外積(相手.長さ1の変位())
    }
}

// @purpose 手動で実装する理由: 幻影型の空間種に Clone・PartialEq・Debug の境界を求めないためである(blitz_math の 変換 と同じ)。
impl<空間種> Clone for 倍精度の向き<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 倍精度の向き<空間種> {}

impl<空間種> PartialEq for 倍精度の向き<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.成分 == 相手.成分
    }
}

impl<空間種> fmt::Debug for 倍精度の向き<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("倍精度の向き").field(&self.成分).finish()
    }
}
