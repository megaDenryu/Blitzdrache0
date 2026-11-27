//! 楕円の半径。

use blitz_design::{MValueObject, M不変Data};

/// 楕円の半径とは、楕円を回す前の横の半径と縦の半径の組のことである。Canvas の `ellipse` の `radiusX` と `radiusY` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 楕円の半径 {
    横: f64,
    縦: f64,
}

impl M不変Data for 楕円の半径 {}
impl MValueObject for 楕円の半径 {}

impl 楕円の半径 {
    /// 横の半径と縦の半径から作る。
    pub const fn from横と縦(横: f64, 縦: f64) -> Self {
        Self { 横, 縦 }
    }

    /// 横と縦の半径が等しい楕円の半径(円の半径)を作る。
    pub const fn from円の半径(半径: f64) -> Self {
        Self { 横: 半径, 縦: 半径 }
    }

    /// 回す前の横の半径。
    pub const fn 横(&self) -> f64 {
        self.横
    }

    /// 回す前の縦の半径。
    pub const fn 縦(&self) -> f64 {
        self.縦
    }
}
