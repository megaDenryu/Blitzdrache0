//! @explain @contract `章List` の中の章の所在。`章List` が名指された章やブロックから章を探したとき、章と位置を組にして持ち、位置を `章List` の外へ漏らさない。

use super::章の位置def::章の位置;
use crate::章;

/// @explain 章の所在とは、`章List` の中の章1つと、その章が `章List` の何番目にあるかの組のことである。`章List` を読んで探したときにだけ作れる。
// @purpose 設計解釈マーカーを付けない。`章List` を借りた参照を持つ一時の組であり、`M不変Data` が持てない参照を持つため。
pub(super) struct 章の所在<'章list> {
    位置: 章の位置,
    章: &'章list 章,
}

impl<'章list> 章の所在<'章list> {
    pub(super) fn new(位置: 章の位置, 章: &'章list 章) -> Self {
        Self { 位置, 章 }
    }

    pub(super) fn 位置(&self) -> 章の位置 {
        self.位置
    }

    pub(super) fn 章(&self) -> &'章list 章 {
        self.章
    }
}
