//! 拡大の倍率。

use blitz_design::{MValueObject, M不変Data};

/// 拡大の倍率とは、局所の横の向きと縦の向きに掛ける倍率の組のことである。Canvas の `scale(横, 縦)` の2つの引数に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 拡大の倍率 {
    横: f64,
    縦: f64,
}

impl M不変Data for 拡大の倍率 {}
impl MValueObject for 拡大の倍率 {}

impl 拡大の倍率 {
    /// 横の倍率と縦の倍率から作る。
    pub const fn from横と縦(横: f64, 縦: f64) -> Self {
        Self { 横, 縦 }
    }

    /// 横と縦に同じ倍率を掛ける拡大の倍率を作る。Canvas の `scale(倍率, 倍率)` に当たる。
    pub const fn from一様な倍率(倍率: f64) -> Self {
        Self { 横: 倍率, 縦: 倍率 }
    }

    /// 横の向きの倍率。
    pub const fn 横(&self) -> f64 {
        self.横
    }

    /// 縦の向きの倍率。
    pub const fn 縦(&self) -> f64 {
        self.縦
    }
}
