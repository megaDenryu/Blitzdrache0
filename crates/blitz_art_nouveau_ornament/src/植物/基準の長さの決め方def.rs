//! 基準の長さの決め方。

use blitz_design::{MValueObject, M不変Data};

use super::基準の長さ;
use crate::幾何::幅と高さ;

/// 基準の長さの決め方とは、パネルの幅と高さから場面の基準の長さを求める式のことである。幅と高さにそれぞれ係数を掛けた小さいほうを取る(JS の `Math.min(幅 * a, 高さ * b)`)。
/// 幅の係数が無いときは、幅で制限せず、高さに係数を掛けた長さだけを取る(JS の `(幅, 高さ) => 高さ`)。既定は幅も高さも係数1である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 基準の長さの決め方 {
    幅の係数: Option<f64>,
    高さの係数: f64,
}

impl M不変Data for 基準の長さの決め方 {}
impl MValueObject for 基準の長さの決め方 {}

impl Default for 基準の長さの決め方 {
    /// 幅と高さの小さいほうをそのまま基準の長さにする決め方。
    fn default() -> Self {
        Self { 幅の係数: Some(1.0), 高さの係数: 1.0 }
    }
}

impl 基準の長さの決め方 {
    /// 幅に掛ける係数を決めた決め方。
    #[must_use]
    pub const fn with幅の係数(&self, 係数: f64) -> Self {
        Self { 幅の係数: Some(係数), ..*self }
    }

    /// 高さに掛ける係数を決めた決め方。
    #[must_use]
    pub const fn with高さの係数(&self, 係数: f64) -> Self {
        Self { 高さの係数: 係数, ..*self }
    }

    /// 幅で制限しない決め方。
    #[must_use]
    pub const fn with幅で制限しない(&self) -> Self {
        Self { 幅の係数: None, ..*self }
    }

    /// パネルの幅と高さに当てはめた基準の長さ。JS の場面の `基準(幅, 高さ)` に当たる。
    pub fn calc基準の長さ(&self, 幅と高さ: 幅と高さ) -> 基準の長さ {
        let 高さ側 = 幅と高さ.高さ() * self.高さの係数;
        match self.幅の係数 {
            Some(係数) => 基準の長さ::from値((幅と高さ.幅() * 係数).min(高さ側)),
            None => 基準の長さ::from値(高さ側),
        }
    }
}
