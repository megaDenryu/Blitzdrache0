//! 矩形。

use blitz_design::{MValueObject, M不変Data};

use super::{ずれ, 幅と高さ, 点};

/// 矩形とは、軸にそろった長方形の場所(区画・枠・部品の場所)のことである。左上の点と幅と高さで持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 矩形 {
    左上: 点,
    幅と高さ: 幅と高さ,
}

impl M不変Data for 矩形 {}
impl MValueObject for 矩形 {}

impl 矩形 {
    /// 左上の点と幅と高さから作る。
    pub const fn from左上と幅と高さ(左上: 点, 幅と高さ: 幅と高さ) -> Self {
        Self { 左上, 幅と高さ }
    }

    /// 左上の点と右下の点から作る。幅と高さは右下から左上を引いた長さである。
    pub fn from左上と右下(左上: 点, 右下: 点) -> Self {
        let 対角 = 右下 - 左上;
        Self::from左上と幅と高さ(左上, 幅と高さ::from幅と高さ(対角.x(), 対角.y()))
    }

    /// 左上の点。
    pub const fn 左上(&self) -> 点 {
        self.左上
    }

    /// 右下の点。
    pub fn 右下(&self) -> 点 {
        self.左上 + ずれ::from成分(self.幅と高さ.幅(), self.幅と高さ.高さ())
    }

    /// 幅と高さ。
    pub const fn 幅と高さ(&self) -> 幅と高さ {
        self.幅と高さ
    }

    /// 左の辺の x。
    pub const fn 左(&self) -> f64 {
        self.左上.x()
    }

    /// 上の辺の y。
    pub const fn 上(&self) -> f64 {
        self.左上.y()
    }

    /// 横の長さ。
    pub const fn 幅(&self) -> f64 {
        self.幅と高さ.幅()
    }

    /// 縦の長さ。
    pub const fn 高さ(&self) -> f64 {
        self.幅と高さ.高さ()
    }

    /// 中心の点。
    pub fn 中心(&self) -> 点 {
        self.左上 + ずれ::from成分(self.幅と高さ.幅() / 2.0, self.幅と高さ.高さ() / 2.0)
    }

    /// 左上の点だけをずれだけ動かした矩形。幅と高さは変えない。
    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        Self::from左上と幅と高さ(self.左上 + ずれ, self.幅と高さ)
    }
}
