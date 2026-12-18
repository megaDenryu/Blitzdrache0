//! @explain 色の成分。

use blitz_art_nouveau_ornament::色::色;
use blitz_design::{MValueObject, M不変Data};
use egui::Color32;
use egui::emath::Numeric;

// @explain @purpose @external 色の成分とは、赤・緑・青(0〜255)と不透明度(0〜1)を、混ぜるために実数で持った色のことである。
// 不透明度を掛けていない値のまま混ぜる。Canvas のグラデーションが、配色点の間を不透明度を掛けずに混ぜるためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 色の成分 {
    赤: f64,
    緑: f64,
    青: f64,
    不透明度: f64,
}

impl M不変Data for 色の成分 {}
impl MValueObject for 色の成分 {}

impl 色の成分 {
    // @explain @external 透明な黒。Canvas が、配色点の無いグラデーションと、放射グラデーションの円が通らない点を塗る色。
    pub(super) const 透明: Self = Self {
        赤: 0.0, 緑: 0.0, 青: 0.0, 不透明度: 0.0
    };

    pub(super) fn from色(色: 色) -> Self {
        Self {
            赤: f64::from(色.赤()),
            緑: f64::from(色.緑()),
            青: f64::from(色.青()),
            不透明度: 色.不透明度(),
        }
    }

    // @explain 相手の色へ割合(0〜1)だけ近づけた色。4つの成分をそれぞれ同じ割合で混ぜる。
    #[must_use]
    pub(super) fn calc間の色(&self, 相手: &Self, 割合: f64) -> Self {
        let 混ぜる = |自分: f64, 相手: f64| 自分 + (相手 - 自分) * 割合;
        Self {
            赤: 混ぜる(self.赤, 相手.赤),
            緑: 混ぜる(self.緑, 相手.緑),
            青: 混ぜる(self.青, 相手.青),
            不透明度: 混ぜる(self.不透明度, 相手.不透明度),
        }
    }

    // @explain @external egui の頂点の色。不透明度に濃さを掛けてから、egui の形(不透明度を掛けた sRGB の8ビット)へ直す。
    pub(super) fn to頂点の色(&self, 濃さ: f64) -> Color32 {
        Color32::from_rgba_unmultiplied(to8ビット(self.赤), to8ビット(self.緑), to8ビット(self.青), to8ビット(self.不透明度 * 濃さ * 255.0))
    }
}

// @explain 0〜255の実数を、いちばん近い8ビットの値にする。範囲の外は端に張り付ける。
fn to8ビット(値: f64) -> u8 {
    u8::from_f64(値.round().clamp(0.0, 255.0))
}
