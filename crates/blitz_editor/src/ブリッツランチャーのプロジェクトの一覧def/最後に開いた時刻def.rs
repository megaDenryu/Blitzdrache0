//! 一覧の並べ替えと保存に使う、協定世界時の経過秒。

use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};
use blitz_design::{MValueObject, M不変Data};

/// 最後に開いた時刻とは、1970年1月1日からの経過秒で表した協定世界時のことである。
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

    pub(crate) fn to協定世界時の時刻(&self) -> blitz_log::協定世界時の時刻 {
        blitz_log::協定世界時の時刻::from経過秒(self.0)
    }
}
