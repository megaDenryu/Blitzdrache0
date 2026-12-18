//! @explain @contract 成分の3つ組: 倍精度の位置・変位・向きが内側に持つ、x・y・zの3つの倍精度の数と、その足し引き・倍・内積・外積の計算。
//! 空間の区別と、位置か変位か向きかの区別は外側の3つの型が持つ。この型はその3つの型の中だけで使い、クレートの外へ出さない。

use blitz_design::{MValueObject, M不変Data};

/// @proof 成分の3つ組とは、x・y・zの3つの倍精度の数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 成分の3つ組 {
    x: f64,
    y: f64,
    z: f64,
}

impl M不変Data for 成分の3つ組 {}
impl MValueObject for 成分の3つ組 {}

impl 成分の3つ組 {
    pub(super) const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub(super) fn x(self) -> f64 {
        self.x
    }

    pub(super) fn y(self) -> f64 {
        self.y
    }

    pub(super) fn z(self) -> f64 {
        self.z
    }

    pub(super) fn 足す(self, 右辺: Self) -> Self {
        Self::new(self.x + 右辺.x, self.y + 右辺.y, self.z + 右辺.z)
    }

    pub(super) fn 引く(self, 右辺: Self) -> Self {
        Self::new(self.x - 右辺.x, self.y - 右辺.y, self.z - 右辺.z)
    }

    pub(super) fn 倍にする(self, 倍率: f64) -> Self {
        Self::new(self.x * 倍率, self.y * 倍率, self.z * 倍率)
    }

    pub(super) fn 内積(self, 右辺: Self) -> f64 {
        self.x * 右辺.x + self.y * 右辺.y + self.z * 右辺.z
    }

    pub(super) fn 外積(self, 右辺: Self) -> Self {
        Self::new(self.y * 右辺.z - self.z * 右辺.y, self.z * 右辺.x - self.x * 右辺.z, self.x * 右辺.y - self.y * 右辺.x)
    }

    // @explain 単精度へ狭めた3つの成分。単精度の範囲を外れるか有限でない成分があれば無い。
    pub(super) fn to単精度(self) -> Option<[f32; 3]> {
        let 狭める = |成分: f64| blitz_math::try_to単精度の無次元量(成分).ok();
        Some([狭める(self.x)?, 狭める(self.y)?, 狭める(self.z)?])
    }
}
