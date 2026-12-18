//! @explain 操作の層の添字: 積み重ねの操作の層の列の中の、層1つの添字。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 操作の層の添字とは、層の積み重ねの操作の層の列の中の、0から数えた添字のことである。下の層ほど小さい。
/// 層の識別子とは別の値である。下へ層を差し込むと、上の層の添字は変わるが、識別子は変わらない。空間の座標である位置とは別の語である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 操作の層の添字(usize);

impl M不変Data for 操作の層の添字 {}
impl MValueObject for 操作の層の添字 {}

impl 操作の層の添字 {
    pub const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// @explain 操作の層の列の中の添字(0から数えた番号)。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}
