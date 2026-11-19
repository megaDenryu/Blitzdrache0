//! 記録した面: 頂点の移動の記録が持つ、面1つの識別子と、角の頂点の並び。

use blitz_design::{MValueObject, M不変Data};

use crate::{面の識別子, 頂点の識別子};

/// 記録した面とは、頂点の移動の記録が持つ面1つについて、面の識別子と、角の頂点の識別子の並びの組のことである。動かした頂点を角に持つ面を記録する。
/// 角は、表から見て反時計回りの並びである。角の頂点は、記録の頂点に全部含まれる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 記録した面 {
    識別子: 面の識別子,
    角の頂点list: Vec<頂点の識別子>,
}

impl M不変Data for 記録した面 {}
impl MValueObject for 記録した面 {}

impl 記録した面 {
    /// 面の識別子と、角の頂点の識別子の並びから、記録した面を作る。
    pub(crate) fn from識別子と角の頂点(識別子: 面の識別子, 角の頂点list: Vec<頂点の識別子>) -> Self {
        Self { 識別子, 角の頂点list }
    }

    /// 面の識別子。
    pub fn 識別子(&self) -> &面の識別子 {
        &self.識別子
    }

    /// 面の角の頂点の識別子の並び。
    pub fn 角の頂点list(&self) -> &[頂点の識別子] {
        &self.角の頂点list
    }
}
