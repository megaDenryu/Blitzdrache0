//! 加速度の単位型。次元の合成(加速度 × 時間 = 速度)を持つ。重力で鉛直の速度を進める計算が最初の利用者である。

use std::ops::Mul;

use super::メートル毎秒;
use super::単位の量の生成Error;
use super::秒;

/// メートル毎秒毎秒単位の加速度。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct メートル毎秒毎秒(f32);

impl メートル毎秒毎秒 {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "メートル毎秒毎秒::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
        Self(値)
    }

    /// 非数と無限大を `単位の量の生成Error::非有限値` で拒む。プログラムの外から来た値と、有限であることを保証できない計算の結果から作るときに使う。
    pub fn try_new(値: f32) -> Result<Self, 単位の量の生成Error> {
        if !値.is_finite() {
            return Err(単位の量の生成Error::非有限値 { 値: f64::from(値) });
        }
        Ok(Self(値))
    }

    /// 値を検査せずに作る。単位の型どうしの演算と `blitz_math` の内側が使い、演算は検査しない(0秒で割れば無限大になる)。
    pub(crate) const fn from検査なしの値(値: f32) -> Self {
        Self(値)
    }

    /// 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

/// 次元の合成: 加速度 × 時間 = 速度。
impl Mul<秒> for メートル毎秒毎秒 {
    type Output = メートル毎秒;
    fn mul(self, 経過時間: 秒) -> メートル毎秒 {
        メートル毎秒::from検査なしの値(self.0 * 経過時間.値())
    }
}
