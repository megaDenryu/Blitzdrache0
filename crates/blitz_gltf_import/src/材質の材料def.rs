//! 材質の材料: 契約a1 の3。glTF の材質1つのうち、エディターの材質に写せる欄。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{材質の係数, 材質の名前, 線形の色};

use crate::画像の材料の番号;

/// 材質の材料とは、glTF の材質から写した、名前・線形の基本色・基本色の画像の材料の番号(有るか無いか)・粗さ・金属度のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 材質の材料 {
    名前: 材質の名前,
    基本色: 線形の色,
    基本色の画像: Option<画像の材料の番号>,
    粗さ: 材質の係数,
    金属度: 材質の係数,
}

impl M不変Data for 材質の材料 {}
impl MValueObject for 材質の材料 {}

impl 材質の材料 {
    /// 名前と基本色と粗さと金属度から、基本色の画像が無い材質の材料を作る。粗さと金属度は、どちらも材質の係数の型である。
    pub(crate) fn from名前と基本色と粗さと金属度(名前: 材質の名前, 基本色: 線形の色, 粗さ: 材質の係数, 金属度: 材質の係数) -> Self {
        Self {
            名前,
            基本色,
            基本色の画像: None,
            粗さ,
            金属度,
        }
    }

    /// 基本色の画像を置き換えた材質の材料。
    #[must_use]
    pub(crate) fn with基本色の画像(self, 基本色の画像: Option<画像の材料の番号>) -> Self {
        Self { 基本色の画像, ..self }
    }

    /// 材質の名前。
    pub(crate) fn 名前(&self) -> &材質の名前 {
        &self.名前
    }

    /// 線形の基本色。
    pub(crate) fn 基本色(&self) -> 線形の色 {
        self.基本色
    }

    /// 基本色の画像の材料の番号。無ければ None を返す。
    pub(crate) fn 基本色の画像(&self) -> Option<画像の材料の番号> {
        self.基本色の画像
    }

    /// 粗さ。
    pub(crate) fn 粗さ(&self) -> 材質の係数 {
        self.粗さ
    }

    /// 金属度。
    pub(crate) fn 金属度(&self) -> 材質の係数 {
        self.金属度
    }
}
