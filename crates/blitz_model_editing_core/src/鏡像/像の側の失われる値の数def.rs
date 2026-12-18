//! @proof 像の側の失われる値の数: 並べ替えで鏡像の層の下へ畳むとき、元の側の値の鏡で置き換わって失われる像の側の値の数。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 像の側の失われる値の数とは、層を鏡像の層の下へ並べ替えるとき、元の側の値の鏡で置き換わって失われる像の側の値(頂点の移動・シェイプキーの変位・スキンウェイト・UV・材質の割り当て)の数のことである。
/// 零なら、並べ替えで失われる像の側の値は無い。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 像の側の失われる値の数(usize);

impl M不変Data for 像の側の失われる値の数 {}
impl MValueObject for 像の側の失われる値の数 {}

impl 像の側の失われる値の数 {
    pub(crate) fn from個数(個数: usize) -> Self {
        Self(個数)
    }

    pub fn 個数(self) -> usize {
        self.0
    }

    // @explain 零か。零なら、並べ替えで失われる像の側の値は無い。
    pub(crate) fn 零か(self) -> bool {
        self.0 == 0
    }

    // @explain 2つの数を足した数。シェイプキーの層は、キーごとの数を足して層の数にする。
    #[must_use]
    pub(crate) fn with加えた(self, 他: Self) -> Self {
        Self(self.0 + 他.0)
    }
}
