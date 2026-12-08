//! 配色点。

use blitz_design::{MValueObject, M不変Data};

use super::色;

/// 配色点とは、グラデーションの上の位置(0〜1)と、その位置の色の組のことである。Canvas の `addColorStop(位置, 色)` の1回に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 配色点 {
    位置: f64,
    色: 色,
}

impl M不変Data for 配色点 {}
impl MValueObject for 配色点 {}

impl 配色点 {
    /// 位置と色から作る。作るのは配色点Listだけであり、位置が0〜1にあることはそこで検査する。
    pub(super) const fn from位置と色(位置: f64, 色: 色) -> Self {
        Self { 位置, 色 }
    }

    /// グラデーションの上の位置(始めで0・終わりで1)。
    pub const fn 位置(&self) -> f64 {
        self.位置
    }

    /// その位置の色。
    pub const fn 色(&self) -> 色 {
        self.色
    }
}
