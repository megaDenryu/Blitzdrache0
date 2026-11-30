//! 下限つきの測り。

use blitz_design::{MValueObject, M不変Data};

/// 下限つきの測りとは、測った値と、その値が割ってはならない下限の組のことである。値が大きいほど良い向きに揃えてあり、下限を割ったかを呼ぶ側が自分で判定しなくて済む。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 下限つきの測り {
    測った値: f64,
    下限: f64,
}

impl M不変Data for 下限つきの測り {}
impl MValueObject for 下限つきの測り {}

impl 下限つきの測り {
    /// 測った値と下限から作る。測りのモジュールの中だけが作る。
    pub(super) const fn from測った値と下限(測った値: f64, 下限: f64) -> Self {
        Self { 測った値, 下限 }
    }

    /// 測った値。
    pub const fn 測った値(&self) -> f64 {
        self.測った値
    }

    /// 測った値が割ってはならない下限。
    pub const fn 下限(&self) -> f64 {
        self.下限
    }

    /// 測った値が下限を割っているか。
    pub fn 下限を割っているか(&self) -> bool {
        self.測った値 < self.下限
    }
}
