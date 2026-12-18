//! @explain 取り込んだ面の番号: 取り込んだメッシュの面の列の中の添字。元の形の面の位置として、取り込んだ面の識別子の中身にもなる。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 取り込んだ面の番号とは、取り込んだメッシュの面の列の中の、0から数えた添字のことである。
/// 取り込んだメッシュが作る面の識別子の位置(`元の形の面の位置::取り込んだ面`)にもなり、保存する。取り込んだ面は細かく分けた面を持たないので、ほかの面を含むのは、その面が自分に等しいときだけである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 取り込んだ面の番号(u32);

impl M不変Data for 取り込んだ面の番号 {}
impl MValueObject for 取り込んだ面の番号 {}

impl 取り込んだ面の番号 {
    /// @explain 番号から作る。範囲は、取り込んだメッシュを作るときに確認する。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // @explain 他の面が、自分を細かく分けた面の1つであるか(自分と等しい面を含む)。取り込んだ面は細かく分けないので、等しいときだけ真である。
    pub(crate) fn 含むか(&self, 他: &Self) -> bool {
        self == 他
    }
}
