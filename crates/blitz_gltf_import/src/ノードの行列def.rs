//! @explain @purpose ノードの行列: glTF のノードの変換を、平行移動を含む4×4の行列(列優先)で持つ。鏡写しの規則(決め7)で、x の鏡映を左右から掛けるために使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変換};

/// @explain ノードの行列とは、ノードのローカル変換を表す、平行移動を含む4×4の行列(列優先。`列[c][r]` は c 列 r 行)のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ノードの行列 {
    列: [[f32; 4]; 4],
}

impl M不変Data for ノードの行列 {}
impl MValueObject for ノードの行列 {}

impl ノードの行列 {
    /// @external @explain 列優先の4×4の配列から作る。glTF の `Node::transform().matrix()` の戻り値がこの並び順である。
    pub(crate) fn from列優先配列(列: [[f32; 4]; 4]) -> Self {
        Self { 列 }
    }

    pub(crate) fn 全成分が有限か(&self) -> bool {
        self.列.iter().flatten().all(|成分| 成分.is_finite())
    }

    /// @explain 左上の3×3(線形の部分)の行列式。倍精度で計算する。
    pub(crate) fn 線形の部分の行列式(&self) -> f64 {
        let [x, y, z] = [0, 1, 2].map(|c| [0, 1, 2].map(|r| f64::from(self.列[c][r])));
        x[0] * (y[1] * z[2] - y[2] * z[1]) - x[1] * (y[0] * z[2] - y[2] * z[0]) + x[2] * (y[0] * z[1] - y[1] * z[0])
    }

    /// @explain x の鏡映 F = diag(−1, 1, 1, 1) を左から掛けた行列(F·L)。どの列も、x の行の成分(平行移動を含む)の符号が変わる。
    #[must_use]
    pub(crate) fn with左から鏡映を掛けた(self) -> Self {
        Self {
            列: self.列.map(|[x, y, z, w]| [-x, y, z, w])
        }
    }

    /// @explain x の鏡映 F を右から掛けた行列(L·F)。x の軸の列の成分の符号が変わる。
    #[must_use]
    pub(crate) fn with右から鏡映を掛けた(self) -> Self {
        let [[x, y, z, w], 残りの列 @ ..] = self.列;
        Self {
            列: [[-x, -y, -z, w], 残りの列[0], 残りの列[1], 残りの列[2]],
        }
    }

    /// @explain 自分の空間から親の空間への変換にする。
    pub(crate) fn to変換(&self) -> 変換<ローカル, ローカル> {
        変換::from列優先配列(self.列)
    }
}
