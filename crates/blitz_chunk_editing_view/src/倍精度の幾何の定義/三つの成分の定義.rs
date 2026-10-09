//! 三つの成分: 倍精度の位置・変位・向きが内側に持つ、x・y・zの3つの倍精度の数と、その足し引き・倍・内積・外積の計算。
//! 空間の区別と、位置か変位か向きかの区別は外側の3つの型が持つ。この型はその3つの型の中だけで使い、クレートの外へ出さない。

use blitz_design::{MValueObject, M不変Data};

/// 三つの成分とは、x・y・zの3つの倍精度の数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 三つの成分 {
    x: f64,
    y: f64,
    z: f64,
}

impl M不変Data for 三つの成分 {}
impl MValueObject for 三つの成分 {}

impl 三つの成分 {
    pub(super) const fn 生成する(x: f64, y: f64, z: f64) -> Self {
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

    pub(super) fn 足す(self, 相手: Self) -> Self {
        Self::生成する(self.x + 相手.x, self.y + 相手.y, self.z + 相手.z)
    }

    pub(super) fn 引く(self, 相手: Self) -> Self {
        Self::生成する(self.x - 相手.x, self.y - 相手.y, self.z - 相手.z)
    }

    pub(super) fn 倍にする(self, 倍率: f64) -> Self {
        Self::生成する(self.x * 倍率, self.y * 倍率, self.z * 倍率)
    }

    pub(super) fn 内積(self, 相手: Self) -> f64 {
        self.x * 相手.x + self.y * 相手.y + self.z * 相手.z
    }

    pub(super) fn 外積(self, 相手: Self) -> Self {
        Self::生成する(self.y * 相手.z - self.z * 相手.y, self.z * 相手.x - self.x * 相手.z, self.x * 相手.y - self.y * 相手.x)
    }

    // 単精度へ狭めた3つの成分。単精度の範囲を外れるか有限でない成分があれば無い。
    pub(super) fn 単精度へ狭める(self) -> Option<[f32; 3]> {
        let 狭める = |成分: f64| blitz_math::倍精度の無次元量を単精度へ狭める(成分).ok();
        Some([狭める(self.x)?, 狭める(self.y)?, 狭める(self.z)?])
    }
}
