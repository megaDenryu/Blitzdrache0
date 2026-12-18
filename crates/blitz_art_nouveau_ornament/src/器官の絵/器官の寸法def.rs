//! @explain 器官の伸びる方向の長さと、それに直交する方向の幅。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 器官の寸法 {
    長さ: f64,
    幅: f64,
}

impl M不変Data for 器官の寸法 {}
impl MValueObject for 器官の寸法 {}

impl 器官の寸法 {
    /// @explain 長さを指定し、幅を0とした寸法を作る。
    pub const fn from長さ(長さ: f64) -> Self {
        Self { 長さ, 幅: 0.0 }
    }

    #[must_use]
    pub const fn with幅(self, 幅: f64) -> Self {
        Self { 幅, ..self }
    }

    /// @explain 伸びる方向の長さ。
    pub const fn 長さ(&self) -> f64 {
        self.長さ
    }

    /// @explain 伸びる方向に直交する幅。
    pub const fn 幅(&self) -> f64 {
        self.幅
    }
}
