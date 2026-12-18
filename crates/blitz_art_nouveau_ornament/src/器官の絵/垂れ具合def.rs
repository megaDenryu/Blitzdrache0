//! @explain 葉が垂れる向きと強さ。

use blitz_design::{MValueObject, M不変Data};

/// @explain 垂れ具合とは、葉が垂れる向きと強さを符号付きの倍率で表した値のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 垂れ具合 {
    倍率: f64,
}

impl M不変Data for 垂れ具合 {}
impl MValueObject for 垂れ具合 {}

impl 垂れ具合 {
    /// @explain 符号付きの倍率から葉の垂れ具合を作る。
    pub const fn from倍率(倍率: f64) -> Self {
        Self { 倍率 }
    }

    /// @explain 葉が垂れる向きと強さの倍率。
    pub const fn 倍率(self) -> f64 {
        self.倍率
    }
}
