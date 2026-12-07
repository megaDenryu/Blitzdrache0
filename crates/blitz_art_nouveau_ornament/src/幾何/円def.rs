//! 円。

use blitz_design::{MValueObject, M不変Data};

use super::点;

/// 円とは、中心の点と半径の組のことである。放射グラデーションの始めと終わりの円に使う。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 円 {
    中心: 点,
    半径: f64,
}

impl M不変Data for 円 {}
impl MValueObject for 円 {}

impl 円 {
    /// 中心と半径から作る。
    pub const fn from中心と半径(中心: 点, 半径: f64) -> Self {
        Self { 中心, 半径 }
    }

    /// 中心の点。
    pub const fn 中心(&self) -> 点 {
        self.中心
    }

    /// 半径。
    pub const fn 半径(&self) -> f64 {
        self.半径
    }
}
