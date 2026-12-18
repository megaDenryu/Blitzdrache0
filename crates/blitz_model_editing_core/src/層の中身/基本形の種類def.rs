//! @explain 基本形の種類: 元の形の層に置ける基本形(箱・円柱・球・平面)の種類と、種類ごとの既定の元の形の層と名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{元の形の層, 円柱の寸法, 平面の寸法, 球の寸法, 箱の寸法};

/// @explain @purpose 基本形の種類とは、元の形の層に置ける基本形(箱・円柱・球・平面)の種類のことである。画面の構造のパネルは、この種類を並べて「足す」のメニューの項目を作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 基本形の種類 {
    箱,
    円柱,
    球,
    平面,
}

impl M不変Data for 基本形の種類 {}
impl MValueObject for 基本形の種類 {}

impl 基本形の種類 {
    /// @explain 「足す」のメニューに並べる順の4つの種類。
    pub const 全部: [Self; 4] = [Self::箱, Self::円柱, Self::球, Self::平面];

    /// @explain @purpose 種類の名前(「箱」「円柱」「球」「平面」)。足したゲームオブジェクトと形の名前に使う。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::箱 => "箱",
            Self::円柱 => "円柱",
            Self::球 => "球",
            Self::平面 => "平面",
        }
    }

    /// @explain @contract この種類の、既定の大きさと分割数の元の形の層。どの形も1メートルの箱に収まる大きさである。
    pub fn to既定の元の形の層(&self) -> 元の形の層 {
        match self {
            Self::箱 => 元の形の層::箱(箱の寸法::default()),
            Self::円柱 => 元の形の層::円柱(円柱の寸法::default()),
            Self::球 => 元の形の層::球(球の寸法::default()),
            Self::平面 => 元の形の層::平面(平面の寸法::default()),
        }
    }
}
