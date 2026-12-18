//! @explain 角速度の単位型。次元の合成（角速度 × 時間 = 角）を持つ。

use std::ops::Mul;

use super::メートル;
use super::メートル毎秒;
use super::ラジアン;
use super::単位の量の生成Error;
use super::秒;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct ラジアン毎秒(f32);

impl ラジアン毎秒 {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "ラジアン毎秒::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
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

    /// @purpose 度毎秒で書いた角速度から生成する。人が回る速さを決めるときは度のほうが取り違えにくい。
    pub fn 度毎秒から(度毎秒: f32) -> Self {
        Self(度毎秒.to_radians())
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

/// @explain 次元の合成: 角速度 × 半径 = 速さ。ラジアンは無次元であるため、回る速さに回転の中心からの長さを掛けると
/// その長さの位置にある点が持つ速さになる。
impl Mul<メートル> for ラジアン毎秒 {
    type Output = メートル毎秒;
    fn mul(self, 半径: メートル) -> メートル毎秒 {
        メートル毎秒::from検査なしの値(self.0 * 半径.値())
    }
}

/// @explain 次元の合成: 角速度 × 時間 = 角。
impl Mul<秒> for ラジアン毎秒 {
    type Output = ラジアン;
    fn mul(self, 経過時間: 秒) -> ラジアン {
        ラジアン::from検査なしの値(self.0 * 経過時間.値())
    }
}
