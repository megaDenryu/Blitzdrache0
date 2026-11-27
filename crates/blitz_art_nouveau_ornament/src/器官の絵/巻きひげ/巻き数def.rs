//! 巻きひげの渦が何周するかを表す値。

use blitz_design::{MValueObject, M不変Data};

/// 巻き数とは、渦が何周するかを表した数のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 巻き数 {
    周の数: f64,
}

impl M不変Data for 巻き数 {}
impl MValueObject for 巻き数 {}

impl 巻き数 {
    /// 端数を含む周の数から巻き数を作る。
    pub const fn from周の数(周の数: f64) -> Self {
        Self { 周の数 }
    }

    /// 渦の周の数。
    pub const fn 周の数(self) -> f64 {
        self.周の数
    }
}
