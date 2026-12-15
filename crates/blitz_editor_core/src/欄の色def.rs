//! 欄の色: 色の欄に出す、赤・緑・青の3つの成分の組。sRGB の色であり、不透明度は持たない(今の製品の色の欄が赤・緑・青だけであるため)。
//! egui の色の型は層3へ入れない。層4が、この型の成分から画面の色を作る。

use blitz_design::{MValueObject, M不変Data};

use crate::欄の色の成分;

/// 欄の色とは、色の欄に出す、赤・緑・青の3つの成分の組のことである。不透明度は持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 欄の色 {
    赤: 欄の色の成分,
    緑: 欄の色の成分,
    青: 欄の色の成分,
}

impl M不変Data for 欄の色 {}
impl MValueObject for 欄の色 {}

impl 欄の色 {
    /// 赤・緑・青の成分から作る。
    pub fn from赤と緑と青(赤: 欄の色の成分, 緑: 欄の色の成分, 青: 欄の色の成分) -> Self {
        Self { 赤, 緑, 青 }
    }

    /// 赤だけを置き換えた色。
    #[must_use]
    pub fn with赤(self, 赤: 欄の色の成分) -> Self {
        Self { 赤, ..self }
    }

    /// 緑だけを置き換えた色。
    #[must_use]
    pub fn with緑(self, 緑: 欄の色の成分) -> Self {
        Self { 緑, ..self }
    }

    /// 青だけを置き換えた色。
    #[must_use]
    pub fn with青(self, 青: 欄の色の成分) -> Self {
        Self { 青, ..self }
    }

    /// 赤の成分。
    pub fn 赤(&self) -> 欄の色の成分 {
        self.赤
    }

    /// 緑の成分。
    pub fn 緑(&self) -> 欄の色の成分 {
        self.緑
    }

    /// 青の成分。
    pub fn 青(&self) -> 欄の色の成分 {
        self.青
    }
}
