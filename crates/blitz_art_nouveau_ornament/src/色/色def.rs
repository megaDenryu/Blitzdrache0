//! 色。

use blitz_design::{MValueObject, M不変Data};

/// 色とは、赤・緑・青の8ビットの値と、0〜1の不透明度の組のことである。CSS の `#2d2217` と `rgba(96, 68, 34, 0.42)` の両方を表す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 色 {
    赤: u8,
    緑: u8,
    青: u8,
    不透明度: f64,
}

impl M不変Data for 色 {}
impl MValueObject for 色 {}

impl 色 {
    /// CSS の `#rrggbb` の6桁を `0xrrggbb` で書いた数から、不透明な色を作る。
    pub const fn from16進(値: u32) -> Self {
        let [_, 赤, 緑, 青] = 値.to_be_bytes();
        Self { 赤, 緑, 青, 不透明度: 1.0 }
    }

    /// CSS の `rgb(赤, 緑, 青)` の3つの値から、不透明な色を作る。
    pub const fn from赤緑青(赤: u8, 緑: u8, 青: u8) -> Self {
        Self { 赤, 緑, 青, 不透明度: 1.0 }
    }

    /// 不透明度だけを替えた色。CSS の `rgba(…, 不透明度)` の最後の値に当たる。
    #[must_use]
    pub const fn with不透明度(&self, 不透明度: f64) -> Self {
        Self { 不透明度, ..*self }
    }

    /// 赤の8ビットの値。
    pub const fn 赤(&self) -> u8 {
        self.赤
    }

    /// 緑の8ビットの値。
    pub const fn 緑(&self) -> u8 {
        self.緑
    }

    /// 青の8ビットの値。
    pub const fn 青(&self) -> u8 {
        self.青
    }

    /// 0(透明)〜1(不透明)の不透明度。
    pub const fn 不透明度(&self) -> f64 {
        self.不透明度
    }

    /// 2つの色の明るさの比。WCAG 2 のコントラスト比であり、明るい方の相対輝度に 0.05 を足した値を、暗い方の相対輝度に 0.05 を足した値で割る。1(同じ明るさ)から21(白と黒)までの値になる。不透明度は見ない。
    pub fn calc明るさの比(&self, 相手: 色) -> f64 {
        let (自分の輝度, 相手の輝度) = (self.calc相対輝度(), 相手.calc相対輝度());
        (自分の輝度.max(相手の輝度) + 0.05) / (自分の輝度.min(相手の輝度) + 0.05)
    }

    /// sRGB の色の相対輝度(0 が黒、1 が白)。各成分をガンマを外した線形の値へ戻し、人の目の感度で重み付けして足す。
    fn calc相対輝度(&self) -> f64 {
        let 線形 = |成分: u8| {
            let 値 = f64::from(成分) / 255.0;
            if 値 <= 0.04045 {
                値 / 12.92
            } else {
                ((値 + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * 線形(self.赤) + 0.7152 * 線形(self.緑) + 0.0722 * 線形(self.青)
    }
}
