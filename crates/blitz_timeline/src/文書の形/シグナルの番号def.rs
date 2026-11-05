//! トラックのシグナルの並びの中の位置。呼び出しが指すシグナルを、トラックの中から探すために使う。

use blitz_design::{MValueObject, M不変Data};

/// シグナルの番号とは、1つのトラックのシグナルの並びの中の、0から数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct シグナルの番号(usize);

impl M不変Data for シグナルの番号 {}
impl MValueObject for シグナルの番号 {}

impl シグナルの番号 {
    /// 並びの中の位置からシグナルの番号を作る。
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// シグナルの番号を、並びの中の位置で読む。
    pub const fn 位置(&self) -> usize {
        self.0
    }
}
