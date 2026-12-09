//! 進行の時点: 今の章と今の時間帯の組。

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の番号, 章の番号};

/// 進行の時点とは、物語が今どの章のどの時間帯にいるかを、章の番号と時間帯の番号の組で表す値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 進行の時点 {
    章: 章の番号,
    時間帯: 時間帯の番号,
}

impl M不変Data for 進行の時点 {}
impl MValueObject for 進行の時点 {}

impl 進行の時点 {
    /// 章の番号と時間帯の番号から作る。
    pub fn new(章: 章の番号, 時間帯: 時間帯の番号) -> Self {
        Self { 章, 時間帯 }
    }

    /// 今の章の番号。
    pub fn 章(&self) -> 章の番号 {
        self.章
    }

    /// 今の時間帯の番号。
    pub fn 時間帯(&self) -> 時間帯の番号 {
        self.時間帯
    }
}
