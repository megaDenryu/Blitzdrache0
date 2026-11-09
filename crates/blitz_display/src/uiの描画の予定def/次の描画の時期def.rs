//! 次の描画の時期: 再描画の予定が、イベントループが眠る前に答える、次に描くのはいつかの区別。

use std::time::Instant;

use blitz_design::{MResult, MValueObject, M不変Data};
use winit::event_loop::ControlFlow;

/// 次の描画の時期とは、直ちに描くか、ある時刻まで待ってから描くか、描く理由が無いので出来事を待つかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 次の描画の時期Result {
    直ちに,
    時刻まで待つ(Instant),
    求めない,
}

impl M不変Data for 次の描画の時期Result {}
impl MValueObject for 次の描画の時期Result {}
impl MResult for 次の描画の時期Result {}

impl 次の描画の時期Result {
    /// 直ちに描くか。
    pub(crate) fn 直ちに描くか(&self) -> bool {
        matches!(self, Self::直ちに)
    }

    /// イベントループが眠るときの流れの指定。時刻まで待つならその時刻まで眠り、直ちに描くときと描く理由が無いときは出来事を待つ。
    pub(crate) fn toイベントループの流れ(&self) -> ControlFlow {
        match self {
            Self::直ちに | Self::求めない => ControlFlow::Wait,
            Self::時刻まで待つ(時刻) => ControlFlow::WaitUntil(*時刻),
        }
    }
}
