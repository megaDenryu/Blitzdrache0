//! @explain 箱の中の操作の番号: 手動編集の層の中の操作の列の中の、操作1つの番号。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 箱の中の操作の番号とは、手動編集の層の中の操作の列の中の、0から数えた番号のことである。要素を作った操作が、箱の中の何番目の操作かを指す。
/// 箱の中の操作は、末尾へ足すか、取り消しで末尾から取り除くかだけなので、一度足した操作の番号は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 箱の中の操作の番号(usize);

impl M不変Data for 箱の中の操作の番号 {}
impl MValueObject for 箱の中の操作の番号 {}

impl 箱の中の操作の番号 {
    /// @explain 0から数えた番号から、箱の中の操作の番号を作る。
    pub const fn from番号(番号: usize) -> Self {
        Self(番号)
    }

    /// @explain 箱の中の操作の番号を、0から数えた番号として返す。
    pub const fn 番号(&self) -> usize {
        self.0
    }
}
