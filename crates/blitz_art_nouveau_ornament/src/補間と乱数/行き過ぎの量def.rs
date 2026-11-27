//! 行き過ぎの量。

use blitz_design::{MValueObject, M不変Data};

/// 行き過ぎの量とは、行き過ぎて戻る補間が1をどれだけ行き過ぎるかを決める数のことである。JS の `calc行き過ぎて戻る補間` の2つ目の引数に当たり、既定は JS と同じ1.25である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 行き過ぎの量 {
    値: f64,
}

impl M不変Data for 行き過ぎの量 {}
impl MValueObject for 行き過ぎの量 {}

impl 行き過ぎの量 {
    /// 数から作る。
    pub const fn from値(値: f64) -> Self {
        Self { 値 }
    }

    /// 行き過ぎの量の数。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}

impl Default for 行き過ぎの量 {
    /// JS の `calc行き過ぎて戻る補間` の既定の1.25。
    fn default() -> Self {
        Self::from値(1.25)
    }
}
