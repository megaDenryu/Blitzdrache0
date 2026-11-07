//! タイムラインのトラックの並びの中の位置。呼び出しが指すクリップとシグナルを、タイムラインの中から探すために使う。

use blitz_design::{MValueObject, M不変Data};

/// トラックの番号とは、タイムラインのトラックの並びの中の、0から数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct トラックの番号(usize);

impl M不変Data for トラックの番号 {}
impl MValueObject for トラックの番号 {}

impl トラックの番号 {
    /// 並びの中の位置からトラックの番号を作る。
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// トラックの番号を、並びの中の位置で読む。
    pub const fn 位置(&self) -> usize {
        self.0
    }
}
