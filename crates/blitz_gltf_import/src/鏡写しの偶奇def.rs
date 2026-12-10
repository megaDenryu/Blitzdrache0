//! 鏡写しの偶奇: 根から自分までの線形の部分の行列式の符号の偶奇。奇数のノードは、x を鏡に写した形を指す。

use blitz_design::{MValueObject, M不変Data};

use crate::ノードの行列;

/// 鏡写しの偶奇とは、取り込む根から自分までのノードの変換の、線形の部分の行列式が負であるものの個数の偶奇のことである。取り込む根の偶奇は偶数である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum 鏡写しの偶奇 {
    /// 鏡に写していない向きである。
    偶数,
    /// 鏡に写した向きである。
    奇数,
}

impl M不変Data for 鏡写しの偶奇 {}
impl MValueObject for 鏡写しの偶奇 {}

impl 鏡写しの偶奇 {
    /// 親の偶奇に、自分の行列式が負なら1を足した偶奇。
    pub(crate) fn with自分の行列式を足した(self, 自分の行列式: f64) -> Self {
        match (self, 自分の行列式 < 0.0) {
            (偶奇, false) => 偶奇,
            (Self::偶数, true) => Self::奇数,
            (Self::奇数, true) => Self::偶数,
        }
    }

    /// 奇数か。
    pub(crate) fn 奇数か(&self) -> bool {
        matches!(self, Self::奇数)
    }

    /// 自分(親の偶奇)と、ノード自身の偶奇で、行列に鏡映を掛け直した行列(F^(親の偶奇) · L · F^(自分の偶奇))。どの深さでも、元の変換の積と見た目が変わらない。
    pub(crate) fn 鏡映を掛け直す(self, 自分の偶奇: Self, 行列: ノードの行列) -> ノードの行列 {
        let 左を掛けた = if self.奇数か() { 行列.with左から鏡映を掛けた() } else { 行列 };
        if 自分の偶奇.奇数か() { 左を掛けた.with右から鏡映を掛けた() } else { 左を掛けた }
    }
}
