//! @proof @external @coupled 曲線の点: 道路の曲線の計算の途中で使う、倍精度の3次元の点。成分の順は東・高さ・南であり、three.js の `Vector3` の x・y・z と同じ順で距離を足し合わせる(ブラウザ版と同じ丸めにするため)。

use blitz_design::{MValueObject, M不変Data};

/// @proof 曲線の点とは、道路の曲線の上か、曲線を決める点を、東・高さ・南の倍精度のメートルで表したもののことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 曲線の点 {
    東: f64,
    高さ: f64,
    南: f64,
}

impl M不変Data for 曲線の点 {}
impl MValueObject for 曲線の点 {}

impl 曲線の点 {
    pub(crate) const fn new(東: f64, 高さ: f64, 南: f64) -> Self {
        Self { 東, 高さ, 南 }
    }

    pub(crate) fn 東(&self) -> f64 {
        self.東
    }

    pub(crate) fn 高さ(&self) -> f64 {
        self.高さ
    }

    pub(crate) fn 南(&self) -> f64 {
        self.南
    }

    // @explain @external 端の外側を補う点。この点から見た相手の点の鏡像であり、three.js の `subVectors(この点, 相手).add(この点)` と同じ順で求める。
    pub(crate) fn 相手を映した点(&self, 相手: Self) -> Self {
        Self::new(self.東 - 相手.東 + self.東, self.高さ - 相手.高さ + self.高さ, self.南 - 相手.南 + self.南)
    }

    // @explain 相手の点との3次元の距離の2乗。
    pub(crate) fn 距離の2乗(&self, 相手: Self) -> f64 {
        let 東の差 = self.東 - 相手.東;
        let 高さの差 = self.高さ - 相手.高さ;
        let 南の差 = self.南 - 相手.南;
        東の差 * 東の差 + 高さの差 * 高さの差 + 南の差 * 南の差
    }

    // @explain 相手の点との3次元の距離。
    pub(crate) fn 距離(&self, 相手: Self) -> f64 {
        self.距離の2乗(相手).sqrt()
    }
}
