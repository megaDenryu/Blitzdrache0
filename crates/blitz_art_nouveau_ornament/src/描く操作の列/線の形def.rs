//! 線の形。

use blitz_design::{MValueObject, M不変Data};

use super::{線の端, 線の継ぎ目};

/// @proof @external 線の形とは、線を引くときの太さ・端の形・継ぎ目の形の組のことである。Canvas の `lineWidth`・`lineCap`・`lineJoin` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 線の形 {
    太さ: f64,
    端: 線の端,
    継ぎ目: 線の継ぎ目,
}

impl M不変Data for 線の形 {}
impl MValueObject for 線の形 {}

impl Default for 線の形 {
    /// @explain @external Canvas の既定と同じ、太さ1・平らな端・マイターの継ぎ目。
    fn default() -> Self {
        Self {
            太さ: 1.0,
            端: 線の端::default(),
            継ぎ目: 線の継ぎ目::default(),
        }
    }
}

impl 線の形 {
    /// @explain 局所の座標の線の太さ。
    pub const fn 太さ(&self) -> f64 {
        self.太さ
    }

    /// @explain 開いた部分経路の両端の形。
    pub const fn 端(&self) -> 線の端 {
        self.端
    }

    /// @explain 区間のつながる角の形。
    pub const fn 継ぎ目(&self) -> 線の継ぎ目 {
        self.継ぎ目
    }

    /// @explain @external @contract 太さだけを替えた線の形。Canvas と同じく、0以下か有限でない太さは無視して今の太さのままにする。
    #[must_use]
    pub fn with太さ(&self, 太さ: f64) -> Self {
        if !太さ.is_finite() || 太さ <= 0.0 {
            return *self;
        }
        Self { 太さ, ..*self }
    }

    #[must_use]
    pub const fn with端(&self, 端: 線の端) -> Self {
        Self { 端, ..*self }
    }

    #[must_use]
    pub const fn with継ぎ目(&self, 継ぎ目: 線の継ぎ目) -> Self {
        Self { 継ぎ目, ..*self }
    }
}
