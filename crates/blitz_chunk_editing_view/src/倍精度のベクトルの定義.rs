//! 倍精度のベクトル: 光線と三角形の交差とカメラの向きの計算が使う、倍精度の3成分のベクトル。クレートの中だけで使う計算の器である。
//!
//! blitz_math の `位置` と `方向` は単精度で持ち、外積と内積を公開しない。交差の計算は辺の外積と内積を倍精度で繰り返すため、この器で計算し、
//! 結果だけを `位置` と `メートル` へ狭めて外へ出す。外へ見せないのは、空間の区別を持たない生の3成分を公開の署名へ出さないためである。

use blitz_math::{メートル, ワールド, 位置};

/// 倍精度のベクトルとは、x・y・zの3成分を倍精度で持つ計算の途中の値のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 倍精度のベクトル {
    x: f64,
    y: f64,
    z: f64,
}

impl 倍精度のベクトル {
    pub(crate) const fn 成分から作る(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub(crate) fn 位置から作る(位置: 位置<ワールド>) -> Self {
        Self::成分から作る(f64::from(位置.x().値()), f64::from(位置.y().値()), f64::from(位置.z().値()))
    }

    pub(crate) fn 単精度の成分から作る(成分: [f32; 3]) -> Self {
        Self::成分から作る(f64::from(成分[0]), f64::from(成分[1]), f64::from(成分[2]))
    }

    pub(crate) fn x(self) -> f64 {
        self.x
    }

    pub(crate) fn y(self) -> f64 {
        self.y
    }

    pub(crate) fn z(self) -> f64 {
        self.z
    }

    pub(crate) fn 足す(self, 相手: Self) -> Self {
        Self::成分から作る(self.x + 相手.x, self.y + 相手.y, self.z + 相手.z)
    }

    pub(crate) fn 引く(self, 相手: Self) -> Self {
        Self::成分から作る(self.x - 相手.x, self.y - 相手.y, self.z - 相手.z)
    }

    pub(crate) fn 倍にする(self, 倍率: f64) -> Self {
        Self::成分から作る(self.x * 倍率, self.y * 倍率, self.z * 倍率)
    }

    pub(crate) fn 内積(self, 相手: Self) -> f64 {
        self.x * 相手.x + self.y * 相手.y + self.z * 相手.z
    }

    pub(crate) fn 外積(self, 相手: Self) -> Self {
        Self::成分から作る(self.y * 相手.z - self.z * 相手.y, self.z * 相手.x - self.x * 相手.z, self.x * 相手.y - self.y * 相手.x)
    }

    // 長さが0か有限でないベクトルは向きを持たないため、正規化できない。
    pub(crate) fn 正規化する(self) -> Option<Self> {
        let 長さ = self.内積(self).sqrt();
        (長さ.is_finite() && 長さ > 0.0).then(|| self.倍にする(1.0 / 長さ))
    }

    // 単精度へ狭めた位置。単精度の範囲を外れる成分は有限でない位置になるため、無いとして返す。
    pub(crate) fn 位置へ狭める(self) -> Option<位置<ワールド>> {
        let 狭める = |成分: f64| blitz_math::倍精度の無次元量を単精度へ狭める(成分).ok().map(メートル::生成する);
        Some(位置::生成する(狭める(self.x)?, 狭める(self.y)?, 狭める(self.z)?))
    }
}
