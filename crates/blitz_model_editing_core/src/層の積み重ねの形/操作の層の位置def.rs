//! 操作の層の位置: 積み重ねの操作の層の列の中の、層1つの位置。

use blitz_design::{MValueObject, M不変Data};

/// 操作の層の位置とは、層の積み重ねの操作の層の列の中の、0から数えた位置のことである。下の層ほど小さい。
/// 層の識別子とは別の値である。下へ層を差し込むと、上の層の位置は変わるが、識別子は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 操作の層の位置(usize);

impl M不変Data for 操作の層の位置 {}
impl MValueObject for 操作の層の位置 {}

impl 操作の層の位置 {
    /// 列の中の位置から操作の層の位置を作る。
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// 操作の層の位置を、列の中の位置で読む。
    pub const fn 位置(&self) -> usize {
        self.0
    }
}
