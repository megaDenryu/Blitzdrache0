//! @explain @contract 画素で数えた半径: 画像のブラシの半径。画像の画素で数え、UV の図の拡大率に依らない。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::半径に対する距離の比;

use super::{画素で数えた半径の生成Error, 画素で数えた距離の二乗};

/// @explain @contract 画素で数えた半径とは、画像のブラシが届く、ブラシの軌跡からの距離の上限を、画像の画素で数えた正の有限値のことである。UV の図を拡大しても、同じ半径のブラシは同じ画素を塗る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 画素で数えた半径(f32);

impl M不変Data for 画素で数えた半径 {}
impl MValueObject for 画素で数えた半径 {}

impl 画素で数えた半径 {
    /// @explain 画素の数から作る。正の有限値でなければ断る。
    pub fn try_from画素の数(画素の数: f32) -> Result<Self, 画素で数えた半径の生成Error> {
        if !画素の数.is_finite() || 画素の数 <= 0.0 {
            return Err(画素で数えた半径の生成Error::正の有限値でない { 画素の数 });
        }
        Ok(Self(画素の数))
    }

    pub fn 画素の数(&self) -> f32 {
        self.0
    }

    // @explain @purpose @contract 軌跡からの距離の二乗が半径に対して占める比を計算して返す。距離が半径以上なら(ブラシが届かないため) `None` を返す。半径の外かどうかの判定はこの1か所だけで行う。
    // 比は倍精度で計算する。0以上で半径より短い距離を半径で割った倍精度の商は、丸めても1に届かないため、半径の内側の画素が丸め誤差で欠けない。
    pub(super) fn find距離の比(&self, 距離の二乗: 画素で数えた距離の二乗) -> Option<半径に対する距離の比> {
        半径に対する距離の比::from比(f64::from(距離の二乗.値()).sqrt() / f64::from(self.0))
    }
}
