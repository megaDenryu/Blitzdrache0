//! @explain 球の寸法: 元の形の層の球の、半径と、経度と緯度の分割数。欄に並べる項目の列と、項目1つを置き換える操作も持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::{元の形の長さ, 元の形の項目, 元の形の項目と今の値, 元の形の項目の値, 元の形の項目の置き換えError, 周の分割数, 球の項目, 緯度の分割数};

/// @explain @contract 球の寸法とは、球の半径と、経度の分割数(3以上64以下)と、緯度の分割数(南の極から北の極までを分ける数。2以上64以下)のことである。値の範囲は、フィールドの型が保証する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 球の寸法 {
    半径: 元の形の長さ,
    経度の分割数: 周の分割数,
    緯度の分割数: 緯度の分割数,
}

impl M不変Data for 球の寸法 {}
impl MValueObject for 球の寸法 {}

/// @explain @purpose @external 既定の球は、半径0.5メートルで、1メートルの箱に収まる。経度の分割数は32、緯度の分割数は16であり、Blender の球の既定と同じく、足した直後に丸く見える。
impl Default for 球の寸法 {
    fn default() -> Self {
        Self {
            半径: 元の形の長さ::from範囲内のメートル(メートル::new(0.5)),
            経度の分割数: 周の分割数::from範囲内の数(32),
            緯度の分割数: 緯度の分割数::from範囲内の数(16),
        }
    }
}

impl 球の寸法 {
    // @purpose @coupled 全部の項目を名指しで受けて作る。項目を足すと、保存の形の呼び出しがコンパイルで止まり、保存から黙って落ちない。
    pub(crate) fn from全項目(半径: 元の形の長さ, 経度の分割数: 周の分割数, 緯度の分割数: 緯度の分割数) -> Self {
        Self {
            半径, 経度の分割数, 緯度の分割数
        }
    }

    // @explain @coupled 全部の項目を、フィールドの宣言の順に返す。項目を足すと、保存の形の呼び出しがコンパイルで止まる。
    pub(crate) fn 全項目(&self) -> (元の形の長さ, 周の分割数, 緯度の分割数) {
        (self.半径, self.経度の分割数, self.緯度の分割数)
    }

    #[must_use]
    pub fn with半径(self, 半径: 元の形の長さ) -> Self {
        Self { 半径, ..self }
    }

    #[must_use]
    pub fn with経度の分割数(self, 経度の分割数: 周の分割数) -> Self {
        Self { 経度の分割数, ..self }
    }

    #[must_use]
    pub fn with緯度の分割数(self, 緯度の分割数: 緯度の分割数) -> Self {
        Self { 緯度の分割数, ..self }
    }

    pub fn 半径(&self) -> 元の形の長さ {
        self.半径
    }

    pub fn 経度の分割数(&self) -> 周の分割数 {
        self.経度の分割数
    }

    pub fn 緯度の分割数(&self) -> 緯度の分割数 {
        self.緯度の分割数
    }

    /// @explain 欄に並べる順の項目と今の値の列。半径・経度の分割数・緯度の分割数の3つである。
    pub fn 項目list(&self) -> Vec<元の形の項目と今の値> {
        球の項目::全部.into_iter().map(|項目| 元の形の項目と今の値::from項目と今の値(元の形の項目::球(項目), self.項目の今の値(項目))).collect()
    }

    /// @explain @contract 項目1つだけを、渡した値で置き換えた寸法。値の種類が項目と違うか、範囲の外なら断る。
    pub fn try_with項目の値(&self, 項目: 球の項目, 値: 元の形の項目の値) -> Result<Self, 元の形の項目の置き換えError> {
        let 欄の項目 = 元の形の項目::球(項目);
        Ok(match 項目 {
            球の項目::半径 => self.with半径(値.try_to長さ(欄の項目)?),
            球の項目::経度の分割数 => self.with経度の分割数(値.try_to分割数(欄の項目)?),
            球の項目::緯度の分割数 => self.with緯度の分割数(値.try_to分割数(欄の項目)?),
        })
    }

    // @explain 項目の今の値。
    fn 項目の今の値(&self, 項目: 球の項目) -> 元の形の項目の値 {
        match 項目 {
            球の項目::半径 => 元の形の項目の値::長さ(self.半径.メートル()),
            球の項目::経度の分割数 => 元の形の項目の値::分割数(u32::from(self.経度の分割数.数())),
            球の項目::緯度の分割数 => 元の形の項目の値::分割数(u32::from(self.緯度の分割数.数())),
        }
    }
}
