//! 声の命令の番号: 主スレッドが命令を送るたびに1つ増やす番号。音を出すスレッドが「この番号より前の命令の波形はもう持っていない」と知らせるのに使う(判断7)。

use blitz_design::{MValueObject, M不変Data};

/// 声の命令の番号とは、主スレッドが送った声の命令に、送った順に付ける番号のことである。最初の命令が1であり、0は「まだ1つも受け取っていない」を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 声の命令の番号 {
    値: u64,
}

impl M不変Data for 声の命令の番号 {}
impl MValueObject for 声の命令の番号 {}

impl 声の命令の番号 {
    /// まだ1つも受け取っていないことを表す番号。
    pub(super) fn zero() -> Self {
        Self { 値: 0 }
    }

    /// 原子的な数から読んだ値から作る。
    pub(super) fn from値(値: u64) -> Self {
        Self { 値 }
    }

    /// 原子的な数へ書く値。
    pub(super) fn 値(&self) -> u64 {
        self.値
    }

    /// 次の番号。
    #[must_use]
    pub(super) fn 次(&self) -> Self {
        Self { 値: self.値.saturating_add(1) }
    }
}
