//! @explain 視点が求める描画: シーンビューのカメラが描く前に視点を整えた後、次の描画をいつ求めるかを再描画の予定へ伝える値。
//! 移動キーを押しているあいだは描画ごとに視点を進めるため描き続け、離した後は注視点の印を消す時刻に1回描く。

use std::time::Instant;

use blitz_design::{MValueObject, M不変Data};

/// @explain 視点が求める描画とは、移動キーを押しているので描き続けるか、注視点の印を消す時刻に描くか、視点の側からは描画を求めないかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 視点が求める描画 {
    描き続ける,
    時刻に描く(Instant),
    求めない,
}

impl M不変Data for 視点が求める描画 {}
impl MValueObject for 視点が求める描画 {}

impl 視点が求める描画 {
    /// @explain 時刻に描くならその時刻。描き続けるときと求めないときは無い。
    pub(crate) fn 描く時刻(self) -> Option<Instant> {
        match self {
            Self::時刻に描く(時刻) => Some(時刻),
            Self::描き続ける | Self::求めない => None,
        }
    }

    /// @explain 2枚のシーンビューの視点が求める描画のうち、早い方。どちらかが描き続けるなら描き続け、どちらも時刻に描くなら早い時刻に描き、片方だけが時刻に描くならその時刻に描く。
    #[must_use]
    pub(crate) fn 早い方を選ぶ(self, ほか: Self) -> Self {
        match (self, ほか) {
            (Self::描き続ける, _) | (_, Self::描き続ける) => Self::描き続ける,
            (Self::時刻に描く(一つ目), Self::時刻に描く(二つ目)) => Self::時刻に描く(一つ目.min(二つ目)),
            (Self::時刻に描く(時刻), Self::求めない) | (Self::求めない, Self::時刻に描く(時刻)) => Self::時刻に描く(時刻),
            (Self::求めない, Self::求めない) => Self::求めない,
        }
    }
}
