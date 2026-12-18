//! 曲線の上の最寄りの位置。

use blitz_design::{MValueObject, M不変Data};

/// @proof 曲線の上の最寄りの位置とは、三次曲線の上で目標の点にいちばん近い位置(媒介変数)と、そこから目標までの距離の組のことである。JS の `{ t, 距離 }` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 曲線の上の最寄りの位置 {
    位置: f64,
    距離: f64,
}

impl M不変Data for 曲線の上の最寄りの位置 {}
impl MValueObject for 曲線の上の最寄りの位置 {}

impl 曲線の上の最寄りの位置 {
    /// @explain @contract 曲線の上の位置と距離から作る。作るのは三次曲線の `find最寄りの位置` だけである。
    pub(super) const fn from位置と距離(位置: f64, 距離: f64) -> Self {
        Self { 位置, 距離 }
    }

    /// @proof 曲線の上の位置(始点で0・終点で1の媒介変数。JS の `t`)。
    pub const fn 位置(&self) -> f64 {
        self.位置
    }

    pub const fn 距離(&self) -> f64 {
        self.距離
    }
}
