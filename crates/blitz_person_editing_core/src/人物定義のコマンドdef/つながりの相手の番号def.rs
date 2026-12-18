//! @explain つながりの相手の番号: 人物定義のつながりの相手の List の中での、0から数えた位置。

use blitz_design::{MValueObject, M不変Data};

/// @explain つながりの相手の番号とは、人物定義のつながりの相手を書いた順に並べたとき、その相手が何番目かを0から数えた位置のことである。相手を足すときは、足した相手が持つ番号を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct つながりの相手の番号 {
    位置: usize,
}

impl M不変Data for つながりの相手の番号 {}
impl MValueObject for つながりの相手の番号 {}

impl つながりの相手の番号 {
    /// @explain 0から数えた位置から作る。
    pub fn from位置(位置: usize) -> Self {
        Self { 位置 }
    }

    /// @explain 0から数えた位置。
    pub fn 位置(&self) -> usize {
        self.位置
    }
}
