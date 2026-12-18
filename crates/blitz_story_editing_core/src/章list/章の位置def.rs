//! @explain @contract `章List` の中の章の位置。`章List` を定義するモジュール `章list` で、検索で見つかった章の位置と、末尾へ章を挿す位置から作る。位置は `章List` の外へ公開しない。

use blitz_design::{MValueObject, M不変Data};

/// @explain 章の位置とは、`章List` の中の章の、先頭から0で数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 章の位置 {
    添字: usize,
}

impl M不変Data for 章の位置 {}
impl MValueObject for 章の位置 {}

impl 章の位置 {
    pub(super) fn new(添字: usize) -> Self {
        Self { 添字 }
    }

    pub(super) fn 添字(self) -> usize {
        self.添字
    }
}
