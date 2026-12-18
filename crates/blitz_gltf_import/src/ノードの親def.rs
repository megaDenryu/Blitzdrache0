//! @explain ノードの親: ノードの材料の列で、ノードの親が何かを表す。

use blitz_design::{MValueObject, M不変Data};

use crate::ノードの番号;

/// @explain ノードの親とは、ノードの材料の親のことであり、取り込む根か、列の中の前にあるノードのどちらかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ノードの親 {
    /// @explain シーンの根のノードであり、親は取り込む根である。
    取り込む根,
    前のノード(ノードの番号),
}

impl M不変Data for ノードの親 {}
impl MValueObject for ノードの親 {}
