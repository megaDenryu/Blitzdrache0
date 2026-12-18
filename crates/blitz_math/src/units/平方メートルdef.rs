//! @explain 面積の単位型。長さどうしの積がこの次元を持ち、曲げ拘束の勾配が三角形の面積ベクトルの長さと辺の長さの比を作るときに現れる。
//! 長さを面積で割ると逆長さ(毎メートル)になり、面積どうしの比は無次元である。

use std::cmp::Ordering;
use std::ops::{Div, Mul};

use super::meter::メートル;
use super::単位の量の生成Error;
use super::逆メートルdef::逆メートル;

/// @explain @contract 平方メートル単位の面積。生値の取り出しは境界(GPU・外部API)専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(transparent)]
pub struct 平方メートル(f32);

impl 平方メートル {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "平方メートル::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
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

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

/// @explain 次元の合成: 長さ × 長さ = 面積。
impl Mul for メートル {
    type Output = 平方メートル;
    fn mul(self, 右辺: Self) -> 平方メートル {
        平方メートル(self.値() * 右辺.値())
    }
}

/// @explain 同じ次元どうしの比。無次元量になる。
impl Div for 平方メートル {
    type Output = f32;
    fn div(self, 分母: Self) -> f32 {
        self.0 / 分母.0
    }
}

/// @explain 次元の合成: 長さ ÷ 面積 = 逆長さ。
impl Div<平方メートル> for メートル {
    type Output = 逆メートル;
    fn div(self, 面積: 平方メートル) -> 逆メートル {
        逆メートル::from検査なしの値(self.値() / 面積.0)
    }
}

impl PartialOrd for 平方メートル {
    fn partial_cmp(&self, 右辺: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&右辺.0)
    }
}
