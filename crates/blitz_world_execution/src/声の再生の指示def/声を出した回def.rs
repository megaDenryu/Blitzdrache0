//! @explain @purpose 声を出した回: ゲームが台詞の行を画面に出すたびに変える番号。同じ行をもう一度開いたときや、同じ文の行が続いたときに、ホストが鳴らし直すために持つ。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 声を出した回とは、ゲームが台詞の行を画面に出すたびに変える番号のことである。同じ値が続く間、ホストは声を鳴らし直さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 声を出した回 {
    番号: u64,
}

impl M不変Data for 声を出した回 {}
impl MValueObject for 声を出した回 {}

impl 声を出した回 {
    pub fn from番号(番号: u64) -> Self {
        Self { 番号 }
    }

    pub fn 番号(&self) -> u64 {
        self.番号
    }
}
