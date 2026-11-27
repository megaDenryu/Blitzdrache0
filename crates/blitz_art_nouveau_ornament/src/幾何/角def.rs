//! 角。

use std::ops::{Add, Neg, Sub};

use blitz_design::{MValueObject, M不変Data};

use super::ずれ;

/// 角とは、ラジアンで表した回転の量か向きのことである。画面の座標(y は下向き)なので、正の角は時計回りに見える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 角 {
    ラジアン: f64,
}

impl M不変Data for 角 {}
impl MValueObject for 角 {}

impl 角 {
    /// ラジアンの数から角を作る。
    pub const fn fromラジアン(ラジアン: f64) -> Self {
        Self { ラジアン }
    }

    /// ラジアンの数。
    pub const fn ラジアン(&self) -> f64 {
        self.ラジアン
    }

    /// ずれの向き。JS の `Math.atan2(y, x)` に当たる。
    pub fn fromずれの向き(ずれ: ずれ) -> Self {
        Self::fromラジアン(ずれ.y().atan2(ずれ.x()))
    }
}

impl Add for 角 {
    type Output = 角;

    /// 2つの角を足した角。
    fn add(self, 相手: 角) -> 角 {
        角::fromラジアン(self.ラジアン + 相手.ラジアン)
    }
}

impl Sub for 角 {
    type Output = 角;

    /// この角から相手の角を引いた角。
    fn sub(self, 相手: 角) -> 角 {
        角::fromラジアン(self.ラジアン - 相手.ラジアン)
    }
}

impl Neg for 角 {
    type Output = 角;

    /// 向きを逆にした角。
    fn neg(self) -> 角 {
        角::fromラジアン(-self.ラジアン)
    }
}
