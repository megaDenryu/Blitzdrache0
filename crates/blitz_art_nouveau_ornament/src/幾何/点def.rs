//! 点。

use std::ops::{Add, Sub};

use blitz_design::{MValueObject, M不変Data};

use super::ずれ;

/// @proof @external 点とは、キャンバスの座標(CSS ピクセルの大きさ。y は下向き)の上の位置のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 点 {
    x: f64,
    y: f64,
}

impl M不変Data for 点 {}
impl MValueObject for 点 {}

impl 点 {
    pub const fn from座標(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn x(&self) -> f64 {
        self.x
    }

    pub const fn y(&self) -> f64 {
        self.y
    }
}

impl Add<ずれ> for 点 {
    type Output = 点;

    /// @explain @purpose 点をずれだけ動かした点。成分ごとに JS の `p.x + d.x` と同じ式で足す。
    fn add(self, ずれ: ずれ) -> 点 {
        点::from座標(self.x + ずれ.x(), self.y + ずれ.y())
    }
}

impl Sub<点> for 点 {
    type Output = ずれ;

    /// @explain @purpose 相手の点からこの点へのずれ。成分ごとに JS の `p.x - q.x` と同じ式で引く。
    fn sub(self, 相手: 点) -> ずれ {
        ずれ::from成分(self.x - 相手.x, self.y - 相手.y)
    }
}
