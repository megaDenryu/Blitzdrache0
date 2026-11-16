//! 箱の寸法の材料: 箱の寸法を作る前の、検めていない値の束。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 箱の寸法の材料とは、箱の寸法を作るために渡す、まだ検めていない幅・奥行き・高さと軸ごとの分割数の束のことである。画面の欄の値を束ね、箱の寸法の生成で検める。
/// 既定の値は、幅・奥行き・高さが1メートルで、分割数が1である。`with〜` で1項目ずつ置き換える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 箱の寸法の材料 {
    幅: メートル,
    奥行き: メートル,
    高さ: メートル,
    幅の分割数: u32,
    奥行きの分割数: u32,
    高さの分割数: u32,
}

impl M不変Data for 箱の寸法の材料 {}
impl MValueObject for 箱の寸法の材料 {}

impl Default for 箱の寸法の材料 {
    fn default() -> Self {
        let 一メートル = メートル::new(1.0);
        Self {
            幅: 一メートル,
            奥行き: 一メートル,
            高さ: 一メートル,
            幅の分割数: 1,
            奥行きの分割数: 1,
            高さの分割数: 1,
        }
    }
}

impl 箱の寸法の材料 {
    /// 幅を置き換えた材料。
    #[must_use]
    pub fn with幅(self, 幅: メートル) -> Self {
        Self { 幅, ..self }
    }

    /// 奥行きを置き換えた材料。
    #[must_use]
    pub fn with奥行き(self, 奥行き: メートル) -> Self {
        Self { 奥行き, ..self }
    }

    /// 高さを置き換えた材料。
    #[must_use]
    pub fn with高さ(self, 高さ: メートル) -> Self {
        Self { 高さ, ..self }
    }

    /// 幅の向きの分割数を置き換えた材料。
    #[must_use]
    pub fn with幅の分割数(self, 幅の分割数: u32) -> Self {
        Self { 幅の分割数, ..self }
    }

    /// 奥行きの向きの分割数を置き換えた材料。
    #[must_use]
    pub fn with奥行きの分割数(self, 奥行きの分割数: u32) -> Self {
        Self { 奥行きの分割数, ..self }
    }

    /// 高さの向きの分割数を置き換えた材料。
    #[must_use]
    pub fn with高さの分割数(self, 高さの分割数: u32) -> Self {
        Self { 高さの分割数, ..self }
    }

    /// 幅。
    pub fn 幅(&self) -> メートル {
        self.幅
    }

    /// 奥行き。
    pub fn 奥行き(&self) -> メートル {
        self.奥行き
    }

    /// 高さ。
    pub fn 高さ(&self) -> メートル {
        self.高さ
    }

    /// 幅の向きの分割数。
    pub fn 幅の分割数(&self) -> u32 {
        self.幅の分割数
    }

    /// 奥行きの向きの分割数。
    pub fn 奥行きの分割数(&self) -> u32 {
        self.奥行きの分割数
    }

    /// 高さの向きの分割数。
    pub fn 高さの分割数(&self) -> u32 {
        self.高さの分割数
    }
}
