//! 画素の半径: 画像の筆の半径。画像の画素で数え、UV の図の拡大率に依らない。

use blitz_design::{MValueObject, M不変Data};

use super::画素の半径の生成Error;

/// 画素の半径とは、画像の筆が届く、筆の軌跡からの距離の上限を、画像の画素で数えた正の有限値のことである。UV の図を拡大しても、同じ半径の筆は同じ画素を塗る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 画素の半径(f32);

impl M不変Data for 画素の半径 {}
impl MValueObject for 画素の半径 {}

impl 画素の半径 {
    /// 画素の数から作る。正の有限値でなければ断る。
    pub fn try_from画素の数(画素の数: f32) -> Result<Self, 画素の半径の生成Error> {
        if !画素の数.is_finite() || 画素の数 <= 0.0 {
            return Err(画素の半径の生成Error::正の有限値でない { 画素の数 });
        }
        Ok(Self(画素の数))
    }

    /// 半径の画素の数。
    pub fn 画素の数(&self) -> f32 {
        self.0
    }
}
