//! 永続世界の位置を保持するf64精度のメートル単位。

use std::ops::{Add, Mul, Sub};

use glam::DVec3;

use super::単位の量の生成Error;
use super::{メートル, 単位変換Error};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct 大域メートル(f64);

impl 大域メートル {
    pub const fn new(値: f64) -> Self {
        assert!(値.is_finite(), "大域メートル::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
        Self(値)
    }

    /// 非数と無限大を `単位の量の生成Error::非有限値` で拒む。プログラムの外から来た値と、有限であることを保証できない計算の結果から作るときに使う。
    pub fn try_new(値: f64) -> Result<Self, 単位の量の生成Error> {
        if !値.is_finite() {
            return Err(単位の量の生成Error::非有限値 { 値: 値 });
        }
        Ok(Self(値))
    }

    /// 値を検査せずに作る。単位の型どうしの演算と `blitz_math` の内側が使い、演算は検査しない(0秒で割れば無限大になる)。
    pub(crate) const fn from検査なしの値(値: f64) -> Self {
        Self(値)
    }

    pub fn 値(&self) -> f64 {
        self.0
    }

    /// f32のメートルをf64へ広げる。広げる変換は値を変えない。
    pub fn fromメートル(長さ: メートル) -> Self {
        Self(f64::from(長さ.値()))
    }

    /// f64のメートルを最も近いf32のメートルへ狭める。標準ライブラリはf64からf32への型付き変換を持たないため、
    /// glamのベクタ縮小を1成分に使い(`大域秒::try_to秒` と同じ形)、表現範囲を超えて無限大になった結果を型付きエラーにする。
    pub fn try_toメートル(&self) -> Result<メートル, 単位変換Error> {
        if !self.0.is_finite() {
            return Err(単位変換Error::非有限値);
        }
        let 狭めた = DVec3::splat(self.0).as_vec3().x;
        if !狭めた.is_finite() {
            return Err(単位変換Error::単精度範囲外);
        }
        Ok(メートル::new(狭めた))
    }
}

impl Add for 大域メートル {
    type Output = Self;

    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}

impl Sub for 大域メートル {
    type Output = Self;

    fn sub(self, 右辺: Self) -> Self {
        Self(self.0 - 右辺.0)
    }
}

impl Mul<f64> for 大域メートル {
    type Output = Self;

    fn mul(self, 倍率: f64) -> Self {
        Self(self.0 * 倍率)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 非有限と単精度の範囲を超える長さを拒む() {
        assert_eq!(大域メートル::from検査なしの値(f64::NAN).try_toメートル(), Err(単位変換Error::非有限値));
        assert_eq!(大域メートル::new(1.0e300).try_toメートル(), Err(単位変換Error::単精度範囲外));
    }
}
