//! ずれ。

use std::ops::{Add, Mul};

use blitz_design::{MValueObject, M不変Data};

/// ずれとは、点から点への向きと長さ(平行移動の量・揺れの先端の動き)のことである。点と区別するのは、点どうしは足せず、ずれは足せるためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ずれ {
    x: f64,
    y: f64,
}

impl M不変Data for ずれ {}
impl MValueObject for ずれ {}

impl ずれ {
    /// x の成分と y の成分からずれを作る。
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// x の成分。
    pub const fn x(&self) -> f64 {
        self.x
    }

    /// y の成分。
    pub const fn y(&self) -> f64 {
        self.y
    }

    /// ずれの長さ。JS の `Math.hypot(x, y)` に当たる。
    pub fn calc長さ(&self) -> f64 {
        self.x.hypot(self.y)
    }
}

impl Add for ずれ {
    type Output = ずれ;

    /// 2つのずれを成分ごとに足したずれ。
    fn add(self, 相手: ずれ) -> ずれ {
        ずれ::new(self.x + 相手.x, self.y + 相手.y)
    }
}

impl Mul<f64> for ずれ {
    type Output = ずれ;

    /// 成分ごとに倍率を掛けたずれ。
    fn mul(self, 倍率: f64) -> ずれ {
        ずれ::new(self.x * 倍率, self.y * 倍率)
    }
}
