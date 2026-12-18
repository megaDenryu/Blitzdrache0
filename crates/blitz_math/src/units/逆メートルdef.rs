//! @explain 逆長さの単位型。単位長さあたりに光が失われる割合(消散係数)がこの次元を持つ。

use std::ops::{Add, Mul, Sub};

use super::メートル;
use super::単位の量の生成Error;

/// @contract 毎メートル単位の逆長さ。生値の取り出しは境界（GPU・外部API）専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct 逆メートル(f32);

impl 逆メートル {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "逆メートル::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
        Self(値)
    }

    /// @explain 非数と無限大を `単位の量の生成Error::非有限値` で拒む。プログラムの外から来た値と、有限であることを保証できない計算の結果から作るときに使う。
    pub fn try_new(値: f32) -> Result<Self, 単位の量の生成Error> {
        if !値.is_finite() {
            return Err(単位の量の生成Error::非有限値 { 値: f64::from(値) });
        }
        Ok(Self(値))
    }

    /// @explain @contract 値を検査せずに作る。単位の型どうしの演算と `blitz_math` の内側が使い、演算は検査しない(0秒で割れば無限大になる)。
    pub(crate) const fn from検査なしの値(値: f32) -> Self {
        Self(値)
    }

    /// @explain @contract 長さの逆数を取る。尺度高度から指数分布の減衰率を作るときに使う。
    /// 注意: 長さ0を渡すと無限大になる。長さが正であることは呼び出し側の値オブジェクトが保証する。
    pub fn from長さ(長さ: メートル) -> Self {
        Self(1.0 / 長さ.値())
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

impl Add for 逆メートル {
    type Output = Self;
    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}

impl Sub for 逆メートル {
    type Output = Self;
    fn sub(self, 右辺: Self) -> Self {
        Self(self.0 - 右辺.0)
    }
}

impl Mul<f32> for 逆メートル {
    type Output = Self;
    fn mul(self, 倍率: f32) -> Self {
        Self(self.0 * 倍率)
    }
}

// @purpose 逆長さと長さの積は無次元量になり、消散係数と経路長からこの積で得るのが光学的深さである。
// その積をここで演算子として提供しないのは、無次元の光学的深さを表す値オブジェクトがまだ無く、
// 積の結果が生のf32へ落ちるためである。意味を持つ量を単位の無い数値として持ち回れる入口は作らない。
// 光学的深さを値として扱う段階でその型を作り、そのときにこの積を戻す。
