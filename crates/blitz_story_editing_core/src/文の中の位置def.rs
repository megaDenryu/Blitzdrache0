//! 文の中の位置。

use blitz_design::{MValueObject, M不変Data};

/// 文の中の位置とは、文の先頭から数えた文字(Unicode のスカラー値)の数のことである。入力欄の位置(UTF-16 の符号単位の数)ではない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 文の中の位置 {
    先頭から数えた文字数: usize,
}

impl M不変Data for 文の中の位置 {}
impl MValueObject for 文の中の位置 {}

impl 文の中の位置 {
    /// 先頭から数えた文字の数から位置を作る。
    pub fn new(先頭から数えた文字数: usize) -> Self {
        Self { 先頭から数えた文字数 }
    }

    /// 先頭から数えた文字(Unicode のスカラー値)の数。
    pub fn 先頭から数えた文字数(&self) -> usize {
        self.先頭から数えた文字数
    }
}
