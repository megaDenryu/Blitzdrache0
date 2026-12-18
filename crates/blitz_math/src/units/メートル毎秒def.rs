//! @explain 速度の単位型。次元の合成（速度 × 時間 = 距離）の最小例。

use std::ops::{Add, Mul, Sub};

use super::メートル;
use super::単位の量の生成Error;
use super::秒;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct メートル毎秒(f32);

impl メートル毎秒 {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "メートル毎秒::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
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

    /// @purpose @see 無次元の比で伸ばした速度。反発係数を掛ける計算や、低速の抑制の閾値の判定でこの値を参照する(判断14)。
    #[must_use]
    pub fn 比で伸ばす(self, 比: f32) -> Self {
        Self(self.0 * 比)
    }

    /// @explain @see 符号を落とした速さ。低速の反発を抑制する際に閾値と比較するのはこの値である(判断14)。
    #[must_use]
    pub fn 大きさ(&self) -> Self {
        Self(self.0.abs())
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

impl Add for メートル毎秒 {
    type Output = Self;
    fn add(self, 右辺: Self) -> Self {
        Self(self.0 + 右辺.0)
    }
}

impl Sub for メートル毎秒 {
    type Output = Self;
    fn sub(self, 右辺: Self) -> Self {
        Self(self.0 - 右辺.0)
    }
}

/// @explain 次元の合成: 速度 × 時間 = 距離。
impl Mul<秒> for メートル毎秒 {
    type Output = メートル;
    fn mul(self, 経過時間: 秒) -> メートル {
        メートル::from検査なしの値(self.0 * 経過時間.値())
    }
}
