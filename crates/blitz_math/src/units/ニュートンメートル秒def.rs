//! @explain @purpose 回転衝撃の単位型。回転力と時間の積(角運動量と同じ次元)を持ち、回転衝撃のベクトル(`回転衝撃`)の成分と大きさがこの型である。
//! 剛体の角運動量の大きさもこの型で読み、自由回転で発散しないことの検査で比較される。

use super::単位の量の生成Error;

/// @contract ニュートンメートル秒単位の回転衝撃(角運動量)の大きさ。生値の取り出しは境界(GPU・外部API)専用と明示する。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[repr(transparent)]
pub struct ニュートンメートル秒(f32);

impl ニュートンメートル秒 {
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "ニュートンメートル秒::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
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
