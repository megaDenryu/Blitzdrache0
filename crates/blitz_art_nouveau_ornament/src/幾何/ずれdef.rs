//! ずれ。

use std::ops::{Add, Div, Mul};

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
    pub const fn from成分(x: f64, y: f64) -> Self {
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

    /// 相手のずれとの内積。
    pub fn calc内積(&self, 相手: ずれ) -> f64 {
        self.x * 相手.x + self.y * 相手.y
    }

    /// 相手のずれとの外積(z の成分)。画面の座標(y が下向き)では、正なら相手が自分から時計回りの側にある。
    pub fn calc外積(&self, 相手: ずれ) -> f64 {
        self.x * 相手.y - self.y * 相手.x
    }

    /// 長さを変えずに直角に回したずれ。回す向きは画面の座標で時計回り(Canvas の `rotate(π / 2)` と同じ向き)である。
    #[must_use]
    pub fn calc直角に回したずれ(&self) -> ずれ {
        ずれ::from成分(-self.y, self.x)
    }
}

impl Add for ずれ {
    type Output = ずれ;

    /// 2つのずれを成分ごとに足したずれ。
    fn add(self, 相手: ずれ) -> ずれ {
        ずれ::from成分(self.x + 相手.x, self.y + 相手.y)
    }
}

impl Mul<f64> for ずれ {
    type Output = ずれ;

    /// 成分ごとに倍率を掛けたずれ。
    fn mul(self, 倍率: f64) -> ずれ {
        ずれ::from成分(self.x * 倍率, self.y * 倍率)
    }
}

impl Div<f64> for ずれ {
    type Output = ずれ;

    /// 成分ごとに数で割ったずれ。単位の長さにするときに、成分ごとに長さで割る JS の式と同じ順で計算するために使う。
    fn div(self, 割る数: f64) -> ずれ {
        ずれ::from成分(self.x / 割る数, self.y / 割る数)
    }
}
