//! ノードの親: ノードの材料の列で、ノードの親が何かを表す。

use blitz_design::{MValueObject, M不変Data};

use crate::ノードの番号;

/// ノードの親とは、ノードの材料の親のことであり、呼び出し側が作る取り込む根か、列の中の前にあるノードのどちらかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ノードの親 {
    /// シーンの根のノードであり、親は取り込む根である。
    取り込む根,
    /// 列の中の前にあるノードが親である。
    前のノード(ノードの番号),
}

impl M不変Data for ノードの親 {}
impl MValueObject for ノードの親 {}
