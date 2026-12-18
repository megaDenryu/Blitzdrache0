//! @explain 円柱の寸法: 元の形の層の円柱の、半径・高さと、周と高さの分割数。欄に並べる項目の列と、項目1つを置き換える操作も持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::{元の形の分割数, 元の形の長さ, 元の形の項目, 元の形の項目と今の値, 元の形の項目の値, 元の形の項目の置き換えError, 円柱の項目, 周の分割数};

/// @proof @contract @explain 円柱の寸法とは、円柱の半径と高さ(y の向きの長さ)と、周の分割数(3以上64以下)と高さの分割数(1以上64以下)のことである。値の範囲は、フィールドの型が保証する。
/// 同じ型の長さが2つあるので、既定の値から `with〜` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 円柱の寸法 {
    半径: 元の形の長さ,
    高さ: 元の形の長さ,
    周の分割数: 周の分割数,
    高さの分割数: 元の形の分割数<1>,
}

impl M不変Data for 円柱の寸法 {}
impl MValueObject for 円柱の寸法 {}

/// @external @contract @explain 既定の円柱は、半径0.5メートル・高さ1メートルで、1メートルの箱に収まる。周の分割数は32(Blender の円柱の既定と同じで、足した直後に丸く見える数)、高さの分割数は1である。
impl Default for 円柱の寸法 {
    fn default() -> Self {
        Self {
            半径: 元の形の長さ::from範囲内のメートル(メートル::new(0.5)),
            高さ: 元の形の長さ::from範囲内のメートル(メートル::new(1.0)),
            周の分割数: 周の分割数::from範囲内の数(32),
            高さの分割数: 元の形の分割数::最小,
        }
    }
}

impl 円柱の寸法 {
    // @contract @coupled @purpose 全部の項目を名指しで受けて作る。項目を足すと、保存の形の呼び出しがコンパイルで止まり、保存から黙って落ちない。
    pub(crate) fn from全項目(半径: 元の形の長さ, 高さ: 元の形の長さ, 周の分割数: 周の分割数, 高さの分割数: 元の形の分割数<1>) -> Self {
        Self {
            半径, 高さ, 周の分割数, 高さの分割数
        }
    }

    // @coupled @explain 全部の項目を、フィールドの宣言の順に返す。項目を足すと、保存の形の呼び出しがコンパイルで止まる。
    pub(crate) fn 全項目(&self) -> (元の形の長さ, 元の形の長さ, 周の分割数, 元の形の分割数<1>) {
        (self.半径, self.高さ, self.周の分割数, self.高さの分割数)
    }

    #[must_use]
    pub fn with半径(self, 半径: 元の形の長さ) -> Self {
        Self { 半径, ..self }
    }

    #[must_use]
    pub fn with高さ(self, 高さ: 元の形の長さ) -> Self {
        Self { 高さ, ..self }
    }

    #[must_use]
    pub fn with周の分割数(self, 周の分割数: 周の分割数) -> Self {
        Self { 周の分割数, ..self }
    }

    #[must_use]
    pub fn with高さの分割数(self, 高さの分割数: 元の形の分割数<1>) -> Self {
        Self { 高さの分割数, ..self }
    }

    pub fn 半径(&self) -> 元の形の長さ {
        self.半径
    }

    pub fn 高さ(&self) -> 元の形の長さ {
        self.高さ
    }

    pub fn 周の分割数(&self) -> 周の分割数 {
        self.周の分割数
    }

    pub fn 高さの分割数(&self) -> 元の形の分割数<1> {
        self.高さの分割数
    }

    /// @explain @contract 欄に並べる順の項目と今の値の列。半径・高さ・周の分割数・高さの分割数の4つである。
    pub fn 項目list(&self) -> Vec<元の形の項目と今の値> {
        円柱の項目::全部.into_iter().map(|項目| 元の形の項目と今の値::from項目と今の値(元の形の項目::円柱(項目), self.項目の今の値(項目))).collect()
    }

    /// @contract @explain 項目1つだけを、渡した値で置き換えた寸法。値の種類が項目と違うか、範囲の外なら断る。
    pub fn try_with項目の値(&self, 項目: 円柱の項目, 値: 元の形の項目の値) -> Result<Self, 元の形の項目の置き換えError> {
        let 欄の項目 = 元の形の項目::円柱(項目);
        Ok(match 項目 {
            円柱の項目::半径 => self.with半径(値.try_to長さ(欄の項目)?),
            円柱の項目::高さ => self.with高さ(値.try_to長さ(欄の項目)?),
            円柱の項目::周の分割数 => self.with周の分割数(値.try_to分割数(欄の項目)?),
            円柱の項目::高さの分割数 => self.with高さの分割数(値.try_to分割数(欄の項目)?),
        })
    }

    // @explain 項目の今の値。
    fn 項目の今の値(&self, 項目: 円柱の項目) -> 元の形の項目の値 {
        match 項目 {
            円柱の項目::半径 => 元の形の項目の値::長さ(self.半径.メートル()),
            円柱の項目::高さ => 元の形の項目の値::長さ(self.高さ.メートル()),
            円柱の項目::周の分割数 => 元の形の項目の値::分割数(u32::from(self.周の分割数.数())),
            円柱の項目::高さの分割数 => 元の形の項目の値::分割数(u32::from(self.高さの分割数.数())),
        }
    }
}
