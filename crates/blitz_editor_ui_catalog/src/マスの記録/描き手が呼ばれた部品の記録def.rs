//! @proof @purpose 描き手が呼ばれた部品の記録: マスの見本の部品1つのために描き手が呼ばれたとき、その材料から作って、マスの記録へ書く値。
//! 記録するのは、部品の種類と、文字を測って注記の桁へ丸めた結果だけである。見本の位置(画面の座標)は記録しない。注記が出たことで見本が動いても、丸めた値が同じなら記録は変わらず、揃え直しの繰り返しが止まるためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::部品の入力の作り手;
use sengen_egui::部品を描く材料;

use super::文字の計測結果def::文字の計測結果;
use super::記録した部品の種類def::記録した部品の種類;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 描き手が呼ばれた部品の記録 {
    種類: 記録した部品の種類,
    文字: 文字の計測結果,
}
impl M不変Data for 描き手が呼ばれた部品の記録 {}
impl MValueObject for 描き手が呼ばれた部品の記録 {}

impl 描き手が呼ばれた部品の記録 {
    pub(crate) fn from材料と部品の入力の作り手(材料: &部品を描く材料<'_>, 作り手: 部品の入力の作り手) -> Self {
        Self {
            種類: 記録した部品の種類::from部品の種類(材料.種類()),
            文字: 文字の計測結果::from材料と部品の入力の作り手(材料, 作り手),
        }
    }

    pub(crate) const fn 種類(&self) -> 記録した部品の種類 {
        self.種類
    }

    /// @explain マスの注記に出す、文字の計測の行。行の頭に、どの部品の行かを示す見出しを付ける。
    pub(crate) fn 計測の注記の行list(&self, 見出し: &str) -> Vec<String> {
        self.文字.注記の行list(見出し)
    }
}
