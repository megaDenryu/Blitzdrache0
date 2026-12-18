//! @explain 横の範囲。

use blitz_design::{MValueObject, M不変Data};

use super::塗る台形;

// @explain 横の範囲とは、ある高さの水平な線の上で、1つの塗る台形が占める左の x から右の x までのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 横の範囲 {
    左: f64,
    右: f64,
}

impl M不変Data for 横の範囲 {}
impl MValueObject for 横の範囲 {}

impl 横の範囲 {
    // @explain 塗る台形を、高さ(台形の上の端か下の端)の水平な線で切った範囲。
    pub(super) fn from台形の高さ(台形: &塗る台形, 高さ: f64) -> Self {
        Self {
            左: 台形.左の辺().calc横の位置(高さ),
            右: 台形.右の辺().calc横の位置(高さ),
        }
    }

    pub(super) const fn 左(&self) -> f64 {
        self.左
    }

    pub(super) const fn 右(&self) -> f64 {
        self.右
    }
}
