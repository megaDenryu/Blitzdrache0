//! UIが求めた時刻: UIの描画の予定が持つ、eguiが時間を置いて求めた再描画のうち最も早い時刻の値。eguiの再描画の要求を受けた値を新しく作る。
//! 描画のたびにUIの実行が要求を出し直すため、UIの描画の予定は描画を終えたときにこの値を空に戻してから、その描画の要求を受け直す。

use std::time::Instant;

use blitz_design::{MValueObject, M不変Data};

use crate::アプリのウインドウdef::再描画の要求;

/// UIが求めた時刻とは、eguiが時間を置いて求めた再描画の時刻のうち最も早いもの、または求めていないという状態のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct UIが求めた時刻(Option<Instant>);

impl M不変Data for UIが求めた時刻 {}
impl MValueObject for UIが求めた時刻 {}

impl UIが求めた時刻 {
    /// 時間を置いた再描画を求めていない値。
    pub(super) fn empty() -> Self {
        Self(None)
    }

    /// 求めた時刻。求めていなければ無い。
    pub(super) fn 時刻(self) -> Option<Instant> {
        self.0
    }

    /// eguiの再描画の要求を受けた値。時間を置く要求は、すでに受けた要求と早い方を残す。待つ時刻が表せないほど先なら、要求が無いのと同じに扱う。直ちに描き直す要求は時刻を持たないため、受けても値を変えない(描き直しはUIの描画の予定が受ける)。
    pub(super) fn with要求(self, 要求: 再描画の要求, 今: Instant) -> Self {
        let 再描画の要求::待つ(待ち時間) = 要求 else {
            return self;
        };
        match 今.checked_add(待ち時間.長さ()) {
            Some(時刻) => Self(Some(self.0.map_or(時刻, |先の時刻| 先の時刻.min(時刻)))),
            None => self,
        }
    }
}
