//! 箱の面の向き: 箱の6つの面が、どの軸のどちら側を向くか。

use blitz_design::{MValueObject, M不変Data};

/// 箱の面の向きとは、箱の面が向く、軸の正か負かの6つの向きのことである。外向きの法線がその向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 箱の面の向き {
    /// x の正の向き。
    Xの正,
    /// x の負の向き。
    Xの負,
    /// y の正の向き。
    Yの正,
    /// y の負の向き。
    Yの負,
    /// z の正の向き。
    Zの正,
    /// z の負の向き。
    Zの負,
}

impl M不変Data for 箱の面の向き {}
impl MValueObject for 箱の面の向き {}

impl 箱の面の向き {
    /// 6つの向きを並べたもの。
    pub const 全部: [Self; 6] = [Self::Xの正, Self::Xの負, Self::Yの正, Self::Yの負, Self::Zの正, Self::Zの負];

    /// 軸の正の向きか。負の向きなら偽である。
    pub fn 正の向きか(&self) -> bool {
        matches!(self, Self::Xの正 | Self::Yの正 | Self::Zの正)
    }
}
