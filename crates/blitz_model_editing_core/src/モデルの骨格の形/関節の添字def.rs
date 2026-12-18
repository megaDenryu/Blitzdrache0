//! @explain 関節の添字: 関節の列(モデルの骨格の骨の列の順の骨の識別子)の中の位置。

use blitz_design::{MValueObject, M不変Data};

/// @contract @explain 関節の添字とは、関節の列(モデルの骨格の骨の列の順の骨の識別子)の中の、関節1つの位置のことである。親の関節の添字は、いつも子の関節の添字より小さい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 関節の添字(usize);

impl M不変Data for 関節の添字 {}
impl MValueObject for 関節の添字 {}

impl 関節の添字 {
    // @explain 関節の列の中の位置から作る。関節の列を作るモデルの骨格だけが作る。
    pub(super) const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// @explain @coupled 関節の列の中の位置。エンジンのジョイントの親の添字へ渡す境界の値である。
    pub const fn 位置(self) -> usize {
        self.0
    }
}
