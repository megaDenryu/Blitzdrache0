//! 輪郭の区間。

use blitz_design::M不変Data;

use crate::幾何::数え上げの番号::to実数;
use crate::幾何::{ずれ, 点};
use crate::補間と乱数::補間::calc線形補間;

#[derive(Debug, Clone, Copy)]
pub(super) enum 輪郭の区間 {
    直線 { 始点: 点, 終点: 点, 刻み数: u32 },
    曲線 { 始点: 点, 制御点1: 点, 制御点2: 点, 終点: 点, 刻み数: u32 },
}

impl M不変Data for 輪郭の区間 {}

#[derive(Debug, Clone, Copy)]
pub(super) struct 刻んだ点 {
    pub(super) 位置: 点,
    pub(super) 向き: ずれ,
}

impl 輪郭の区間 {
    pub(super) fn 刻み数(&self) -> u32 {
        match self {
            Self::直線 { 刻み数, .. } | Self::曲線 { 刻み数, .. } => *刻み数,
        }
    }

    /// @explain 区間の上の、位置(0〜1)にある点と進む向き。JS の `calc区間の点(区間, t)` に当たる。
    pub(super) fn calc刻んだ点(&self, 位置: f64) -> 刻んだ点 {
        match self {
            Self::直線 { 始点, 終点, .. } => 刻んだ点 {
                位置: 点::from座標(calc線形補間(始点.x(), 終点.x(), 位置), calc線形補間(始点.y(), 終点.y(), 位置)),
                向き: *終点 - *始点,
            },
            Self::曲線 { 始点, 制御点1, 制御点2, 終点, .. } => {
                let 制御点list = [*始点, *制御点1, *制御点2, *終点];
                let u = 1.0 - 位置;
                let 重み = [u * u * u, 3.0 * u * u * 位置, 3.0 * u * 位置 * 位置, 位置 * 位置 * 位置];
                let 微分の重み = [-3.0 * u * u, 3.0 * u * u - 6.0 * u * 位置, 6.0 * u * 位置 - 3.0 * 位置 * 位置, 3.0 * 位置 * 位置];
                let 足す = |係数list: &[f64; 4], 軸: fn(&点) -> f64| 制御点list.iter().zip(係数list).fold(0.0, |和, (点, 係数)| 和 + 係数 * 軸(点));
                刻んだ点 {
                    位置: 点::from座標(足す(&重み, 点::x), 足す(&重み, 点::y)),
                    向き: ずれ::from成分(足す(&微分の重み, 点::x), 足す(&微分の重み, 点::y)),
                }
            }
        }
    }

    /// @explain @contract 区間を刻んだ点。最初の区間は始点を含み、後の区間は前の区間の終点と重ならないよう始点を含めない。
    pub(super) fn calc刻んだ点list(&self, 最初の区間か: bool) -> Vec<刻んだ点> {
        let 刻み数 = self.刻み数();
        let 始めの番号 = if 最初の区間か { 0 } else { 1 };
        (始めの番号..=刻み数).map(|番号| self.calc刻んだ点(to実数(番号) / to実数(刻み数))).collect()
    }
}
