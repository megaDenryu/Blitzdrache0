//! 色の止まり。

use blitz_design::{MValueObject, M不変Data};

use super::色;

/// 色の止まりとは、グラデーションの上の位置(0〜1)と、その位置の色の組のことである。Canvas の `addColorStop(位置, 色)` の1回に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 色の止まり {
    位置: f64,
    色: 色,
}

impl M不変Data for 色の止まり {}
impl MValueObject for 色の止まり {}

impl 色の止まり {
    /// 位置と色から作る。作るのは色の止まりの並びだけであり、位置が0〜1にあることはそこで確かめる。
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
