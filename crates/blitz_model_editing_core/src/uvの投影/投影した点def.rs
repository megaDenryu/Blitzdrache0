//! @explain 投影した点: 3次元の位置を投影の平面へ写した点。3次元の長さで測った2成分。

use blitz_design::{MValueObject, M不変Data};

// @explain 投影した点とは、面の角の3次元の位置を、投影の方向の平面へ写した点のことである。成分は3次元の長さ(メートル)で測る。島の大きさをそろえる縮尺を求めるまで、UV の位置にしない。
// 成分を f64 で持つのは、位置を引き算して縮尺を掛ける間の丸め誤差を減らし、UV の位置へ変換するときに1回だけ丸めるためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 投影した点 {
    u: f64,
    v: f64,
}

impl M不変Data for 投影した点 {}
impl MValueObject for 投影した点 {}

impl 投影した点 {
    pub(super) fn from成分(u: f64, v: f64) -> Self {
        Self { u, v }
    }

    pub(super) fn u(self) -> f64 {
        self.u
    }

    pub(super) fn v(self) -> f64 {
        self.v
    }

    // @explain 成分ごとに小さい方を採った点。島の境界箱の左下を求めるときに使う。
    #[must_use]
    pub(super) fn with成分ごとの最小(self, 他: Self) -> Self {
        Self::from成分(self.u.min(他.u), self.v.min(他.v))
    }

    // @explain 成分ごとに大きい方を採った点。島の境界箱の右上を求めるときに使う。
    #[must_use]
    pub(super) fn with成分ごとの最大(self, 他: Self) -> Self {
        Self::from成分(self.u.max(他.u), self.v.max(他.v))
    }
}
