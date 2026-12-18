//! @explain これから作るブロックに付ける識別子。

use crate::ブロック識別子;
use blitz_design::{MValueObject, M不変Data};

/// @explain @coupled 新しいブロック識別子とは、これから作るブロックに付ける識別子のことである。すでに在るブロックを指す識別子と取り違えないために、別の型にする。物語帳の中のブロックの識別子と重ならないことは、この型では確認せず、`章List` が章を書き換える書き換えを作るときに確認する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 新しいブロック識別子 {
    識別子: ブロック識別子,
}

impl M不変Data for 新しいブロック識別子 {}
impl MValueObject for 新しいブロック識別子 {}

impl 新しいブロック識別子 {
    pub(crate) fn new(識別子: ブロック識別子) -> Self {
        Self { 識別子 }
    }

    pub(crate) fn 識別子(&self) -> &ブロック識別子 {
        &self.識別子
    }

    pub(crate) fn into識別子(self) -> ブロック識別子 {
        self.識別子
    }
}
