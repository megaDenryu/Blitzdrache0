//! @explain @purpose 粗マスから地形を生成する計算の結果。高さ場と地表材質の重みを同時に置き換えるため、2つを1つの値で返す。

use blitz_design::{MValueObject, M不変Data};

use crate::地表材質::地表材質の重み;
use crate::高さ場;

/// @explain @contract 粗マスから生成した地形とは、粗マスの塗りから作り直した高さ場と地表材質の重みの組のことである。2つは同じ格子の寸法を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 粗マスから生成した地形 {
    高さ場: 高さ場,
    地表材質の重み: 地表材質の重み,
}

impl M不変Data for 粗マスから生成した地形 {}
impl MValueObject for 粗マスから生成した地形 {}

impl 粗マスから生成した地形 {
    // @contract 前提: 2つは同じ格子の寸法を持つ。呼び出し側は同じ寸法の入力から作った値だけを渡す。
    pub(crate) fn new(高さ場: 高さ場, 地表材質の重み: 地表材質の重み) -> Self {
        Self { 高さ場, 地表材質の重み }
    }

    pub fn 高さ場(&self) -> &高さ場 {
        &self.高さ場
    }

    pub fn 地表材質の重み(&self) -> &地表材質の重み {
        &self.地表材質の重み
    }
}
