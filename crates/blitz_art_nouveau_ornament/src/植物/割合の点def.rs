//! 割合の点。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::{幅と高さ, 点};

/// @proof @purpose 割合の点とは、パネルの幅と高さに対する割合(0〜1)で表した、パネルの中の位置のことである。場面の定義が、根の茎の形・茎の終点・後から付ける部品の位置を書くのに使う。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 割合の点 {
    x: f64,
    y: f64,
}

impl M不変Data for 割合の点 {}
impl MValueObject for 割合の点 {}

impl 割合の点 {
    /// @explain @external 幅に対する割合の x と、高さに対する割合の y から作る。JS の `[x, y]` に当たる。
    pub const fn from座標(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn x(&self) -> f64 {
        self.x
    }

    pub const fn y(&self) -> f64 {
        self.y
    }

    /// @explain @external パネルの幅と高さに当てはめた、キャンバスの座標の点。JS の `toピクセル([x, y])` に当たる。
    pub fn calc画素の点(&self, 幅と高さ: 幅と高さ) -> 点 {
        点::from座標(self.x * 幅と高さ.幅(), self.y * 幅と高さ.高さ())
    }
}
