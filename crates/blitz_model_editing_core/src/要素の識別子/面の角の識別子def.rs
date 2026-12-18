//! @proof 面の角の識別子: 面の角を、面の識別子と、その角の頂点の識別子の組で指す。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::{面の識別子, 頂点の識別子};

/// @proof @contract @purpose 面の角の識別子とは、面の角を、面の識別子と、その角の頂点の識別子の組で指す値のことである。
/// メッシュの面は同じ頂点を2回使わないので、この組は面の角を1つに決める。下の層で要素の数が変わっても、面と頂点の識別子が残っていれば同じ面の角を指す。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 面の角の識別子 {
    面: 面の識別子,
    頂点: 頂点の識別子,
}

impl M不変Data for 面の角の識別子 {}
impl MValueObject for 面の角の識別子 {}
impl MEntityIdentifier for 面の角の識別子 {}

impl 面の角の識別子 {
    /// @explain @contract 面の識別子と、角の頂点の識別子から、面の角の識別子を作る。その面の角がメッシュに実際に存在するかどうかは検査しない。
    pub fn from面と頂点(面: 面の識別子, 頂点: 頂点の識別子) -> Self {
        Self { 面, 頂点 }
    }

    pub fn 面(&self) -> &面の識別子 {
        &self.面
    }

    pub fn 頂点(&self) -> &頂点の識別子 {
        &self.頂点
    }
}
