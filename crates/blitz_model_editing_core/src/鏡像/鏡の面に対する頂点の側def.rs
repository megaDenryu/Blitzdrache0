//! @proof 鏡の面と許容幅に対する入力頂点の分類。
use blitz_design::{MValueObject, M不変Data};

/// @proof 鏡の面に対する頂点の側とは、許容幅の半分以内なら面の上、それより遠ければ残す側か切り落とす側とする分類である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 鏡の面に対する頂点の側 {
    残す側,
    面の上,
    切り落とす側,
}

impl M不変Data for 鏡の面に対する頂点の側 {}
impl MValueObject for 鏡の面に対する頂点の側 {}
