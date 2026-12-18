//! @explain 図形の頂点と三角形。

use blitz_art_nouveau_ornament::幾何::点;
use blitz_design::{MValueObject, M不変Data};

// @explain @purpose 図形の頂点とは、egui の図形を作る途中の三角形の頂点のことである。egui の点の座標の点と、縁のぼかしの濃さ(ぼかしの外側の端で0、それ以外で1)を持つ。
// 色は持たない。グラデーションの色は点から求めるので、切り抜きで頂点を足しても色を補わずに済む。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 図形の頂点 {
    点: 点,
    ぼかしの濃さ: f64, // 塗りの色の不透明度に掛ける0〜1の数
}

impl M不変Data for 図形の頂点 {}
impl MValueObject for 図形の頂点 {}

// @explain 三角形とは、egui の図形を作る途中の、3つの図形の頂点の組のことである。
pub(super) type 三角形 = [図形の頂点; 3];

// @explain 四角形とは、egui の図形を作る途中の、回る順に並べた4つの図形の頂点の組(凸の形)のことである。最初の頂点から扇の形の2つの三角形に分けられる。
pub(super) type 四角形 = [図形の頂点; 4];

impl 図形の頂点 {
    // @explain 塗る所の内側か境目の頂点(ぼかしの濃さ1)。
    pub(super) const fn from内側の点(点: 点) -> Self {
        Self { 点, ぼかしの濃さ: 1.0 }
    }

    // @explain 縁のぼかしの外側の端の頂点(ぼかしの濃さ0)。
    pub(super) const fn fromぼかしの外側の点(点: 点) -> Self {
        Self { 点, ぼかしの濃さ: 0.0 }
    }

    pub(super) const fn 点(&self) -> 点 {
        self.点
    }

    pub(super) const fn ぼかしの濃さ(&self) -> f64 {
        self.ぼかしの濃さ
    }

    // @explain 相手の頂点へ割合(0〜1)だけ進んだ所の頂点。点とぼかしの濃さを同じ割合で混ぜる。
    #[must_use]
    pub(super) fn calc間の頂点(&self, 相手: &Self, 割合: f64) -> Self {
        Self {
            点: self.点 + (相手.点 - self.点) * 割合,
            ぼかしの濃さ: self.ぼかしの濃さ + (相手.ぼかしの濃さ - self.ぼかしの濃さ) * 割合,
        }
    }
}
