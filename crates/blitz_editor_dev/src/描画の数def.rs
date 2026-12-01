//! 描画の数は、0から始まる番号を、描画を何回行ったかという数と区別する。

use blitz_design::{MValueObject, M不変Data};

/// 描画の数とは、範囲に含まれる描画を数えた値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 描画の数 {
    回数: u32,
}

impl M不変Data for 描画の数 {}
impl MValueObject for 描画の数 {}

impl 描画の数 {
    pub(crate) const fn from回数(回数: u32) -> Self {
        Self { 回数 }
    }

    pub(crate) const fn 回数(self) -> u32 {
        self.回数
    }
}
