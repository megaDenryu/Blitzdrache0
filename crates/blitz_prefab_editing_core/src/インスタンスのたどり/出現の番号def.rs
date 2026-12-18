//! @explain 出現の番号: 出現の木の中で出現1つを指す番号。

use blitz_design::{MValueObject, M不変Data};

/// @proof 出現の番号とは、出現の木の中で、出現を作った順(出現の木の先行順)に0から数えた番号のことである。いちばん外側のプレハブの出現は0である。番号はその番号を作った出現の木の中でだけ意味を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 出現の番号(usize);

impl M不変Data for 出現の番号 {}
impl MValueObject for 出現の番号 {}

impl 出現の番号 {
    pub const いちばん外側: Self = Self(0);

    // @explain 出現の木の出現の列の添字から作る。
    pub(super) const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// @purpose 出現の木の出現の列の添字。呼ぶ側が出現ごとの値を列で持つときに使う。
    pub fn 添字(self) -> usize {
        self.0
    }
}
