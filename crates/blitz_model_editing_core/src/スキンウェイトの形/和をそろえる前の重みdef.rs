//! @explain @contract 和をそろえる前の重み: 骨1本の重みの、和を1にそろえる前の値。0 以上の有限の実数で、上限は無い。

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, 和をそろえる前の重みの生成Error};

/// @explain @contract @purpose 和をそろえる前の重みとは、骨1本が頂点1つを動かす強さを、和を1にそろえる前に表す、0 以上の有限の実数のことである。上限は無い。
/// スキンウェイトの自動割り当ての 1/d⁴(d は骨までの距離。単位はメートル)は 1 を超え、d が小さいと大きくなるので、そろえる前の値は 1 以下に限らない。`スキンウェイト::try_from和をそろえる前の骨の重みの組list` がこの値を持つ組を受け、和を1にそろえて `スキンの重み` にする。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 和をそろえる前の重み(f32);

impl M不変Data for 和をそろえる前の重み {}
impl MValueObject for 和をそろえる前の重み {}

impl 和をそろえる前の重み {
    /// @explain 実数が 0 以上の有限値か確認して、和をそろえる前の重みを作る。有限でないか、負なら断る。
    pub fn try_from実数(値: f32) -> Result<Self, 和をそろえる前の重みの生成Error> {
        if !値.is_finite() {
            return Err(和をそろえる前の重みの生成Error::有限でない);
        }
        if 値 < 0.0 {
            return Err(和をそろえる前の重みの生成Error::負である);
        }
        Ok(Self(値))
    }

    /// @explain スキンの重みから、和をそろえる前の重みを作る。スキンの重みは 0 以上 1 以下の有限の実数なので、失敗しない。
    pub fn fromスキンの重み(重み: スキンの重み) -> Self {
        Self(重み.値())
    }

    pub fn 値(&self) -> f32 {
        self.0
    }

    // @explain 2つの重みの和。和が有限でなくなれば断る。同じ骨の重みを足し込む計算が使う。
    pub(crate) fn try_calc和(&self, 他: Self) -> Result<Self, 和をそろえる前の重みの生成Error> {
        Self::try_from実数(self.0 + 他.0)
    }
}
