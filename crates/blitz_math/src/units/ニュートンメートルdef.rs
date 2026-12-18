//! @explain 回転力の単位型。力と腕の長さの積の次元を持ち、回転力のベクトル(`回転力`)の成分と大きさがこの型である。

use super::単位の量の生成Error;

/// @contract ニュートンメートル単位の回転力の大きさ。生値の取り出しは境界(GPU・外部API)専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct ニュートンメートル(f32);

impl ニュートンメートル {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "ニュートンメートル::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
        Self(値)
    }

    /// @contract @explain 非数と無限大を `単位の量の生成Error::非有限値` で拒む。プログラムの外から来た値と、有限であることを保証できない計算の結果から作るときに使う。
    pub fn try_new(値: f32) -> Result<Self, 単位の量の生成Error> {
        if !値.is_finite() {
            return Err(単位の量の生成Error::非有限値 { 値: f64::from(値) });
        }
        Ok(Self(値))
    }

    /// @contract @explain 値を検査せずに作る。単位の型どうしの演算と `blitz_math` の内側が使い、演算は検査しない(0秒で割れば無限大になる)。
    pub(crate) const fn from検査なしの値(値: f32) -> Self {
        Self(値)
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}
