//! @explain 成長の割合と始まりの遅れ。

use blitz_design::{MValueObject, M不変Data};

use crate::補間と乱数::補間::値を割合に収める;

/// @explain @contract 成長の割合とは、場面か1本の茎が育ち切るまでの進みを0〜1で表した割合のことである。0で何も育たず、1ですべての茎が伸び切り、すべての器官が開き切る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 成長の割合 {
    値: f64,
}

impl M不変Data for 成長の割合 {}
impl MValueObject for 成長の割合 {}

impl 成長の割合 {
    /// @explain 値を0〜1に収めた成長の割合を作る。JS の `値を割合に収める(…)` を通した割合に当たる。
    pub fn from収めた値(値: f64) -> Self {
        Self { 値: 値を割合に収める(値) }
    }

    /// @explain ページ全体の成長度を、始まりの遅れの分だけ遅れて育ち始める場面の成長の割合にする。JS の `パネルの植物.render` の `値を割合に収める((成長度 - 遅れ) / (1 - 遅れ))` に当たる。
    pub fn from成長度(成長度: f64, 遅れ: 始まりの遅れ) -> Self {
        let 遅れの量 = 遅れ.calc遅れの量();
        Self::from収めた値((成長度 - 遅れの量) / (1.0 - 遅れの量))
    }

    /// @explain 0〜1の成長の割合の数。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}

/// @explain 始まりの遅れとは、パネルの植物が、ページ全体の成長度のどこまで進んでから育ち始めるかを決める数のことである。JS の `パネルの植物` の `始まりの遅れ` に当たり、0なら遅れず、1なら遅れの量が最大(0.45)になる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 始まりの遅れ {
    値: f64,
}

impl M不変Data for 始まりの遅れ {}
impl MValueObject for 始まりの遅れ {}

impl 始まりの遅れ {
    pub const fn from値(値: f64) -> Self {
        Self { 値 }
    }

    /// @explain 成長度から引く遅れの量。JS の `始まりの遅れ * 0.45` に当たる。
    pub fn calc遅れの量(&self) -> f64 {
        self.値 * 0.45
    }
}
