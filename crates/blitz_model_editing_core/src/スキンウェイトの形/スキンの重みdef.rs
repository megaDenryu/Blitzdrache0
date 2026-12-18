//! @explain @contract スキンの重み: 骨1本が頂点を動かす割合。0 以上 1 以下の有限の実数。

use blitz_design::{MValueObject, M不変Data};

use super::スキンの重みの生成Error;

/// @explain @contract スキンの重みとは、骨1本が頂点1つを動かす割合を表す、0 以上 1 以下の有限の実数のことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct スキンの重み(f32);

impl M不変Data for スキンの重み {}
impl MValueObject for スキンの重み {}

impl スキンの重み {
    /// @explain 実数が 0 以上 1 以下の有限値か確認して、スキンの重みを作る。有限でないか、0 以上 1 以下の範囲外なら断る。
    pub fn try_from実数(値: f32) -> Result<Self, スキンの重みの生成Error> {
        if !値.is_finite() {
            return Err(スキンの重みの生成Error::有限でない);
        }
        if !(0.0..=1.0).contains(&値) {
            return Err(スキンの重みの生成Error::範囲の外);
        }
        Ok(Self(値))
    }

    pub fn 値(&self) -> f32 {
        self.0
    }

    /// @explain 0 の重み。骨が頂点を動かさない。
    pub fn zero() -> Self {
        Self(0.0)
    }

    // @explain @contract 範囲内にあると分かっている実数から作る。前提: 値が 0 以上 1 以下の有限の実数である。破れていればプログラムの誤りとして panic する。
    pub(crate) fn from範囲内の実数(値: f32) -> Self {
        match Self::try_from実数(値) {
            Ok(重み) => 重み,
            Err(理由) => panic!("範囲の中にあるはずの重み{値}が使えない(破れたのはバグである): {理由}"),
        }
    }
}
