//! 幅と高さ。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 幅と高さ {
    幅: f64,
    高さ: f64,
}

impl M不変Data for 幅と高さ {}
impl MValueObject for 幅と高さ {}

impl 幅と高さ {
    pub const fn from幅と高さ(幅: f64, 高さ: f64) -> Self {
        Self { 幅, 高さ }
    }

    pub const fn 幅(&self) -> f64 {
        self.幅
    }

    pub const fn 高さ(&self) -> f64 {
        self.高さ
    }
}
