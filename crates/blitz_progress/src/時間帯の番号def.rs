//! @proof 時間帯の番号: 進行の定義の時間帯の一覧での、時間帯の位置。

use blitz_design::{MValueObject, M不変Data};

/// @proof 時間帯の番号とは、進行の定義の時間帯の一覧での、時間帯の位置を0から数えた値のことである。小さい番号ほど1日の前の時間帯を指す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 時間帯の番号 {
    位置: usize,
}

impl M不変Data for 時間帯の番号 {}
impl MValueObject for 時間帯の番号 {}

impl 時間帯の番号 {
    /// @explain 時間帯の一覧での位置(0から数える)から作る。
    pub fn from位置(位置: usize) -> Self {
        Self { 位置 }
    }

    /// @explain 時間帯の一覧での位置(0から数える)。
    pub fn 位置(&self) -> usize {
        self.位置
    }
}
