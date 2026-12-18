//! @explain 一覧の並べ替えと保存に使う、協定世界時の経過秒。画面には地域の時刻へ変えて見せる。

use blitz_design::{MValueObject, M不変Data};
use blitz_log::{協定世界時からの時差, 地域の時刻};
use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

/// @explain 最後に開いた時刻とは、1970年1月1日からの経過秒で表した協定世界時のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 最後に開いた時刻(u64);

impl M不変Data for 最後に開いた時刻 {}
impl MValueObject for 最後に開いた時刻 {}

impl 最後に開いた時刻 {
    pub(crate) fn try_new() -> Result<Self, SystemTimeError> {
        Ok(Self(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()))
    }

    pub(super) fn from保存した経過秒(経過秒: u64) -> Self {
        Self(経過秒)
    }

    pub(super) fn 保存する経過秒(&self) -> u64 {
        self.0
    }

    // @external @explain 時差は、その時刻に OS の地域の設定が使っていた時差である。一覧のファイルの秒が SystemTime で表せないほど大きいときは、OS に問えないので協定世界時で表す。
    pub(crate) fn to地域の時刻(&self) -> 地域の時刻 {
        let 時差 = UNIX_EPOCH.checked_add(Duration::from_secs(self.0)).map_or_else(協定世界時からの時差::zero, 協定世界時からの時差::from_osの地域の設定);
        地域の時刻::from経過秒と時差(self.0, 時差)
    }
}
