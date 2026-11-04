//! 箱から出た向き。箱の種類の出たが、どの向きで出たかを知るために受け取る。

use blitz_design::{MValueObject, M不変Data};

/// 出た向きとは、再生位置が箱から出た向きのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 出た向き {
    /// 再生位置が前へ進んで、箱の終わりを越えた。
    前へ,
    /// 再生位置が後ろへ飛び移って、箱の外へ出た。
    後ろへ,
    /// 再生を止めた。
    止めた,
}

impl M不変Data for 出た向き {}
impl MValueObject for 出た向き {}
