//! @explain 辺に隣り合う面: 辺を持つ面1つと、その面の角の列の中での辺の向き。

use blitz_design::{MValueObject, M不変Data};

use crate::{面の番号, 頂点の番号};

// @explain 辺に隣り合う面とは、ある辺を角の列の中に持つ面1つと、その面の中で辺が向く向きの組のことである。
// 面の角の列の中で、辺は始点の角(角の添字の角)から終点の角(その次の角。最後の角の次は最初の角)へ向かう。面は表から見て反時計回りに角を並べるので、隣り合う2つの面が表をそろえていれば、同じ辺を逆の向きに通る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 辺に隣り合う面 {
    面: 面の番号,
    角の添字: usize, // 面の角の列の中の、始点の角の添字
    始点: 頂点の番号,
    終点: 頂点の番号,
}

impl M不変Data for 辺に隣り合う面 {}
impl MValueObject for 辺に隣り合う面 {}

impl 辺に隣り合う面 {
    // @explain 面と、始点の角の添字と、始点と終点の頂点から作る。メッシュの隣接表だけが使う。
    pub(super) fn from面と角の添字と始点と終点(面: 面の番号, 角の添字: usize, 始点: 頂点の番号, 終点: 頂点の番号) -> Self {
        Self { 面, 角の添字, 始点, 終点 }
    }

    // @explain 辺を持つ面。
    pub(crate) fn 面(&self) -> 面の番号 {
        self.面
    }

    // @explain 面の角の列の中の、始点の角の添字。終点の角の添字は、その次(最後の角なら0)である。
    pub(crate) fn 角の添字(&self) -> usize {
        self.角の添字
    }

    // @explain 面の角の列の中で、辺が出ていく側の頂点。
    pub(crate) fn 始点(&self) -> 頂点の番号 {
        self.始点
    }

    // @explain 面の角の列の中で、辺が入っていく側の頂点。
    pub(crate) fn 終点(&self) -> 頂点の番号 {
        self.終点
    }
}
