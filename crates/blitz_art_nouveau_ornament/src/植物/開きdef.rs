//! @explain 開き。

use blitz_design::{MValueObject, M不変Data};

use crate::補間と乱数::補間::値を割合に収める;

/// @explain 開きとは、器官が開き切るまでの進みを0〜1で表した割合のことである。0で閉じ、1で開き切る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 開き {
    値: f64,
}

impl M不変Data for 開き {}
impl MValueObject for 開き {}

impl 開き {
    /// @explain 値を0〜1に収めた開きを作る。JS の `値を割合に収める(…)` を通した開きに当たる。
    pub fn from収めた値(値: f64) -> Self {
        Self { 値: 値を割合に収める(値) }
    }

    /// @explain 0〜1の開きの数。JS の `開き` に当たる。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}
