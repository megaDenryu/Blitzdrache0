//! UIが求めた時刻: 再描画の予定が、eguiが時間を置いて求めた再描画のうち最も早い時刻を持ち、eguiの再描画の要求を受ける値。
//! 描画のたびにUIの実行が要求を出し直すため、再描画の予定は描画を終えたときにこの値を空に戻してから、その描画の要求を受け直す。

use std::time::Instant;

use blitz_design::{M不変データ, M値オブジェクト};
use blitz_display::表示の据え付けの定義::再描画の要求;

/// UIが求めた時刻とは、eguiが時間を置いて求めた再描画の時刻のうち最も早いもの、または求めていないことのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct UIが求めた時刻(Option<Instant>);

impl M不変データ for UIが求めた時刻 {}
impl M値オブジェクト for UIが求めた時刻 {}

impl UIが求めた時刻 {
    /// 時間を置いた再描画を求めていない値。
    pub(super) fn 無し() -> Self {
        Self(None)
    }

    /// 求めた時刻。求めていなければ無い。
    pub(super) fn 時刻(self) -> Option<Instant> {
        self.0
    }

    /// eguiの再描画の要求を受けた値にし、直ちに描き直すことを求めたかを返す。時間を置く要求は、すでに受けた要求と早い方を残す。待つ時刻が表せないほど先なら、要求が無いのと同じに扱う。
    pub(super) fn 要求を受ける(&mut self, 要求: 再描画の要求, 今: Instant) -> bool {
        match 要求 {
            再描画の要求::要求なし => false,
            再描画の要求::直ちに => true,
            再描画の要求::待つ(待ち時間) => {
                if let Some(時刻) = 今.checked_add(待ち時間.長さ()) {
                    self.0 = Some(self.0.map_or(時刻, |先の時刻| 先の時刻.min(時刻)));
                }
                false
            }
        }
    }
}
