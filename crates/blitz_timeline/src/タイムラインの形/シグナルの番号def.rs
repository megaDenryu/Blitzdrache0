//! @explain トラックのシグナルの列の中の位置。呼び出しが指すシグナルを、トラックの中から探すために使う。

use blitz_design::{MValueObject, M不変Data};

/// @explain シグナルの番号とは、1つのトラックのシグナルの列の中の、0から数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct シグナルの番号(usize);

impl M不変Data for シグナルの番号 {}
impl MValueObject for シグナルの番号 {}

impl シグナルの番号 {
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    pub const fn 位置(&self) -> usize {
        self.0
    }
}
