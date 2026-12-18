//! @explain 会話の行の番号: 会話の行の List の中での、0から数えた位置。

use blitz_design::{MValueObject, M不変Data};

/// @explain 会話の行の番号とは、1つの会話の行を書いた順に並べたとき、その行が何番目かを0から数えた位置のことである。行を足すときは、足した行が持つ番号を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 会話の行の番号 {
    位置: usize,
}

impl M不変Data for 会話の行の番号 {}
impl MValueObject for 会話の行の番号 {}

impl 会話の行の番号 {
    /// @explain 0から数えた位置から作る。
    pub fn from位置(位置: usize) -> Self {
        Self { 位置 }
    }

    /// @explain 0から数えた位置。
    pub fn 位置(&self) -> usize {
        self.位置
    }
}
