//! 箱の寸法Parameter: 箱の寸法を作る前の、長さを検査していない値の組。

use blitz_design::{MParameter, MValueObject, M不変Data};
use blitz_math::メートル;

use crate::箱の分割数;

/// 箱の寸法Parameterとは、箱の寸法を作るために渡す、幅・奥行き・高さと軸ごとの分割数の組のことである。長さはまだ検査しておらず、箱の寸法を作るときに検査する。分割数は、箱の分割数の型が1以上64以下を保証する。画面の欄の値を集めて作る。
/// 既定の値は、幅・奥行き・高さが1メートルで、分割数が1である。`with〜` で1項目ずつ置き換える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 箱の寸法Parameter {
    幅: メートル,
    奥行き: メートル,
    高さ: メートル,
    幅の分割数: 箱の分割数,
    奥行きの分割数: 箱の分割数,
    高さの分割数: 箱の分割数,
}

impl M不変Data for 箱の寸法Parameter {}
impl MValueObject for 箱の寸法Parameter {}
impl MParameter for 箱の寸法Parameter {}

impl Default for 箱の寸法Parameter {
    fn default() -> Self {
        let 既定の辺の長さ = メートル::new(1.0);
        Self {
            幅: 既定の辺の長さ,
            奥行き: 既定の辺の長さ,
            高さ: 既定の辺の長さ,
            幅の分割数: 箱の分割数::最小,
            奥行きの分割数: 箱の分割数::最小,
            高さの分割数: 箱の分割数::最小,
        }
    }
}

impl 箱の寸法Parameter {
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
    pub fn with幅の分割数(self, 幅の分割数: 箱の分割数) -> Self {
        Self { 幅の分割数, ..self }
    }

    /// 奥行きの向きの分割数を置き換えた材料。
    #[must_use]
    pub fn with奥行きの分割数(self, 奥行きの分割数: 箱の分割数) -> Self {
        Self { 奥行きの分割数, ..self }
    }

    /// 高さの向きの分割数を置き換えた材料。
    #[must_use]
    pub fn with高さの分割数(self, 高さの分割数: 箱の分割数) -> Self {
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
    pub fn 幅の分割数(&self) -> 箱の分割数 {
        self.幅の分割数
    }

    /// 奥行きの向きの分割数。
    pub fn 奥行きの分割数(&self) -> 箱の分割数 {
        self.奥行きの分割数
    }

    /// 高さの向きの分割数。
    pub fn 高さの分割数(&self) -> 箱の分割数 {
        self.高さの分割数
    }
}
