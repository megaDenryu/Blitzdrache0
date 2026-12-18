//! @explain 線形の色: 材質の基本色とブラシの色が使う、線形の RGB。

use blitz_design::{MValueObject, M不変Data};

use super::線形の色の生成Error;

/// @explain @contract @see 線形の色とは、光の強さに比例する(sRGB で符号化する前の)赤・緑・青の3成分のことである。どの成分も0以上1以下の有限値である。
/// 画像の画素は sRGB で符号化した値なので、ブラシで重ねるときと描くときに線形へ直す。色を選ぶ欄は sRGB で見せ、層6が線形へ直してこの型にする(境目の契約の設計の判断9)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 線形の色 {
    赤: f32,
    緑: f32,
    青: f32,
}

impl M不変Data for 線形の色 {}
impl MValueObject for 線形の色 {}

impl 線形の色 {
    /// @explain @contract 3成分から作る。成分の順は赤・緑・青である。どれかが0以上1以下の有限値でなければ断る。
    pub fn try_from成分(成分: [f32; 3]) -> Result<Self, 線形の色の生成Error> {
        if 成分.iter().any(|値| !(0.0..=1.0).contains(値)) {
            return Err(線形の色の生成Error::成分が範囲の外 { 成分 });
        }
        let [赤, 緑, 青] = 成分;
        Ok(Self { 赤, 緑, 青 })
    }

    /// @explain 赤・緑・青の順の3成分。
    pub fn 成分(&self) -> [f32; 3] {
        [self.赤, self.緑, self.青]
    }
}
