//! @purpose クリップから出た向き。クリップの種類の出たが、どの向きで出たかを知るために受け取る。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 出た向き {
    /// @explain 再生位置が前へ進んで、クリップの終わりを越えた。
    前へ,
    /// @explain 再生位置が後ろへ飛び移って、クリップの外へ出た。
    後ろへ,
    止めた,
}

impl M不変Data for 出た向き {}
impl MValueObject for 出た向き {}
