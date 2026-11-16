//! 元の要素: 由来の中の、要素を作る材料になった下の層の要素。

use blitz_design::{MValueObject, M不変Data};

use crate::{辺の両端, 面の識別子, 頂点の識別子};

/// 元の要素とは、ある要素を作る材料になった下の層の要素のことである。頂点・辺・面のどれかである。
/// 押し出しの側面は辺から、ふたは面から作るので、3つを選択肢に持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 元の要素 {
    /// 頂点。頂点の識別子で指す。
    頂点(頂点の識別子),
    /// 辺。両端の頂点の識別子の組で指す。
    辺(辺の両端),
    /// 面。面の識別子で指す。
    面(面の識別子),
}

impl M不変Data for 元の要素 {}
impl MValueObject for 元の要素 {}
