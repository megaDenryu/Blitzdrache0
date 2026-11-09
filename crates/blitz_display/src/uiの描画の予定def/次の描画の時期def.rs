//! 次の描画の時期: UIを描くウインドウが、イベントループが眠る前に答える、次に描くのはいつかの区別。

use std::time::Instant;

use blitz_design::{MResult, MValueObject, M不変Data};
use winit::event_loop::ControlFlow;

/// 次の描画の時期とは、直ちに描くか、ある時刻まで待ってから描くか、描く理由が無いので出来事を待つかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 次の描画の時期Result {
    /// 直ちに描く。
    直ちに,
    /// 指定の時刻まで待ってから描く。
    時刻まで待つ(Instant),
    /// 描く理由が無いので、出来事を待つ。
    求めない,
}

impl M不変Data for 次の描画の時期Result {}
impl MValueObject for 次の描画の時期Result {}
impl MResult for 次の描画の時期Result {}

impl 次の描画の時期Result {
    /// 描く時刻から作る。時刻が無ければ求めない。時刻が今以前なら直ちに、今より後ならその時刻まで待つ。
    pub fn from描く時刻(時刻: Option<Instant>, 今: Instant) -> Self {
        match 時刻 {
            Some(描く時刻) if 描く時刻 <= 今 => Self::直ちに,
            Some(描く時刻) => Self::時刻まで待つ(描く時刻),
            None => Self::求めない,
        }
    }

    /// 2つの時期のうち早い方。直ちにが最も早く、時刻まで待つは早い時刻の方が早く、求めないは他方の時期を妨げない。
    #[must_use]
    pub fn 早い方を選ぶ(self, ほか: Self) -> Self {
        match (self, ほか) {
            (Self::直ちに, _) | (_, Self::直ちに) => Self::直ちに,
            (Self::時刻まで待つ(一つ目), Self::時刻まで待つ(二つ目)) => Self::時刻まで待つ(一つ目.min(二つ目)),
            (Self::時刻まで待つ(時刻), Self::求めない) | (Self::求めない, Self::時刻まで待つ(時刻)) => Self::時刻まで待つ(時刻),
            (Self::求めない, Self::求めない) => Self::求めない,
        }
    }

    /// 直ちに描くか。
    pub fn 直ちに描くか(&self) -> bool {
        matches!(self, Self::直ちに)
    }

    /// イベントループが眠るときの流れの指定。時刻まで待つならその時刻まで眠り、直ちに描くときと描く理由が無いときは出来事を待つ。
    pub fn toイベントループの流れ(&self) -> ControlFlow {
        match self {
            Self::直ちに | Self::求めない => ControlFlow::Wait,
            Self::時刻まで待つ(時刻) => ControlFlow::WaitUntil(*時刻),
        }
    }
}
