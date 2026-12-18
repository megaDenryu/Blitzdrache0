//! @explain @contract 本文の中のブロックの位置。本文の親モジュールで、検索で見つかったブロックの位置と、先頭・末尾へブロックを挿す位置から作る。見つかった位置の `次()`(分割の後半や直前のブロックの後ろへ挿す位置)も同じモジュールで作る。位置は本文の外へ公開しない。

use blitz_design::{MValueObject, M不変Data};

/// @explain ブロックの位置とは、本文の中のブロックの、先頭から0で数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ブロックの位置 {
    添字: usize,
}

impl M不変Data for ブロックの位置 {}
impl MValueObject for ブロックの位置 {}

impl ブロックの位置 {
    pub(super) fn new(添字: usize) -> Self {
        Self { 添字 }
    }

    pub(super) fn 添字(self) -> usize {
        self.添字
    }

    // @explain 1つ後ろの位置。本文の末尾のブロックの次は、ブロックの数に当たる挿す位置になる。
    #[must_use]
    pub(super) fn 次(self) -> Self {
        Self::new(self.添字 + 1)
    }

    // @explain 1つ前の位置。先頭の位置には前が無い。
    pub(super) fn 前(self) -> Option<Self> {
        self.添字.checked_sub(1).map(Self::new)
    }
}
