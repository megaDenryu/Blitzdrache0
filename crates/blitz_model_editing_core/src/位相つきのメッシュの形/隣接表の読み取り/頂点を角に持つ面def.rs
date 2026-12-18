//! @explain 頂点を角に持つ面: 頂点を角に持つ面1つと、その面の角の列の中での角の位置。

use blitz_design::{MValueObject, M不変Data};

use crate::面の番号;

// @explain @contract 頂点を角に持つ面とは、ある頂点を角の列の中に持つ面1つと、その頂点が面の角の列の何番目の角かの組のことである。面は同じ頂点を2回使わないので、1つの面につき角の位置は1つである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 頂点を角に持つ面 {
    面: 面の番号,
    角の添字: usize, // 面の角の列の中の、頂点の角の添字
}

impl M不変Data for 頂点を角に持つ面 {}
impl MValueObject for 頂点を角に持つ面 {}

impl 頂点を角に持つ面 {
    // @explain 面と角の添字から作る。メッシュの隣接表だけが使う。
    pub(super) fn from面と角の添字(面: 面の番号, 角の添字: usize) -> Self {
        Self { 面, 角の添字 }
    }

    // @explain 頂点を角に持つ面。
    pub(crate) fn 面(&self) -> 面の番号 {
        self.面
    }

    // @explain 面の角の列の中の、頂点の角の添字。前の角と次の角は、面の角の列をこの添字の前後へ輪のようにたどって読む。
    pub(crate) fn 角の添字(&self) -> usize {
        self.角の添字
    }
}
