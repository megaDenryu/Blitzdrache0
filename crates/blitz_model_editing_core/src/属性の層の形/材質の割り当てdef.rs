//! @explain @see 材質の割り当て: 材質の層の表の項目1件(どの面へどの材質を割り当てたか)を表す値。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断7。

use blitz_design::{MValueObject, M不変Data};

use crate::{材質の識別子, 面の識別子};

/// @explain @purpose 材質の割り当てとは、材質の層の表の項目1件であり、面の識別子と、その面へ割り当てた材質の識別子の組のことである。面と材質の取り違えを型で防ぐため、無名のタプルにせずこの値で渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 材質の割り当て {
    面: 面の識別子,
    材質: 材質の識別子,
}

impl M不変Data for 材質の割り当て {}
impl MValueObject for 材質の割り当て {}

impl 材質の割り当て {
    pub fn from面と材質(面: 面の識別子, 材質: 材質の識別子) -> Self {
        Self { 面, 材質 }
    }

    pub fn 面(&self) -> &面の識別子 {
        &self.面
    }

    pub fn 材質(&self) -> 材質の識別子 {
        self.材質
    }

    // @explain @purpose この値から面の識別子を取り出して返す。表へ鍵として登録するときに、識別子の複製を避けるために使う。
    pub(super) fn into面(self) -> 面の識別子 {
        self.面
    }
}
