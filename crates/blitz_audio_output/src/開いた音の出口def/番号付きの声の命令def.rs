//! @explain @see 番号付きの声の命令: 声の命令と、主スレッドが付けた送った順の番号の組(判断7)。

use blitz_design::M不変Data;

use super::声の命令def::声の命令;
use super::声の命令の番号def::声の命令の番号;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 番号付きの声の命令 {
    番号: 声の命令の番号,
    命令: 声の命令,
}

impl M不変Data for 番号付きの声の命令 {}

impl 番号付きの声の命令 {
    pub(super) fn new(番号: 声の命令の番号, 命令: 声の命令) -> Self {
        Self { 番号, 命令 }
    }

    pub(super) fn 番号(&self) -> 声の命令の番号 {
        self.番号
    }

    pub(super) fn 鳴らす命令か(&self) -> bool {
        matches!(self.命令, 声の命令::鳴らす(_))
    }

    pub(super) fn into命令(self) -> 声の命令 {
        self.命令
    }
}
