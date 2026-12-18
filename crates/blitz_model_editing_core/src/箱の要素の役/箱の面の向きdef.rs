//! @explain 箱の面の向き: 箱の6つの面が、どの軸のどちら側を向くか。

use blitz_design::{MValueObject, M不変Data};

/// @explain 箱の面の向きとは、箱の面が向く、軸の正か負かの6つの向きのことである。外向きの法線がその向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 箱の面の向き {
    Xの正,
    Xの負,
    Yの正,
    Yの負,
    Zの正,
    Zの負,
}

impl M不変Data for 箱の面の向き {}
impl MValueObject for 箱の面の向き {}

impl 箱の面の向き {
    pub const 全部: [Self; 6] = [Self::Xの正, Self::Xの負, Self::Yの正, Self::Yの負, Self::Zの正, Self::Zの負];

    pub fn 正の向きか(&self) -> bool {
        matches!(self, Self::Xの正 | Self::Yの正 | Self::Zの正)
    }
}
