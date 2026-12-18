//! @explain たどった控え: 出現が中をたどった参照先ごとの控えと、その控えの先頭から何個のノードをたどったか。上限で途中でたどるのを止めた出現は、控えのノードの列の一部だけをたどった。

use blitz_design::{MValueObject, M不変Data};

/// @explain たどった控えとは、出現の木の参照先ごとの控えの列の添字と、その控えの先頭からたどったノードの数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct たどった控え {
    控えの番号: usize,
    たどったノードの数: usize,
}

impl M不変Data for たどった控え {}
impl MValueObject for たどった控え {}

impl たどった控え {
    pub(super) fn from控えの番号とたどったノードの数(控えの番号: usize, たどったノードの数: usize) -> Self {
        Self { 控えの番号, たどったノードの数 }
    }

    /// @explain 出現の木の参照先ごとの控えの列の添字。
    pub(super) fn 控えの番号(&self) -> usize {
        self.控えの番号
    }

    /// @explain 控えの先頭からたどったノードの数。
    pub(super) fn たどったノードの数(&self) -> usize {
        self.たどったノードの数
    }
}
