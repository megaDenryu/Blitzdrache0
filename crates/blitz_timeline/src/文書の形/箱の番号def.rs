//! トラックの箱の並びの中の位置。呼び出しが指す箱を、トラックの中から探すために使う。

use blitz_design::{MValueObject, M不変Data};

/// 箱の番号とは、1つのトラックの箱の並びの中の、0から数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 箱の番号(usize);

impl M不変Data for 箱の番号 {}
impl MValueObject for 箱の番号 {}

impl 箱の番号 {
    /// 並びの中の位置から箱の番号を作る。
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// 箱の番号を、並びの中の位置で読む。
    pub const fn 位置(&self) -> usize {
        self.0
    }
}
