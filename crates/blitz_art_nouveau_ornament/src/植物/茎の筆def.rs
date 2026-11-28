//! 茎の筆。

use blitz_design::{MValueObject, M不変Data};

use crate::色::色;

/// 茎の筆とは、茎の線を1回引くときの色と、区間の太さに足す追加の太さのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 茎の筆 {
    色: 色,
    追加の太さ: f64,
}

impl M不変Data for 茎の筆 {}
impl MValueObject for 茎の筆 {}

impl 茎の筆 {
    // 色と追加の太さから作る。作るのは茎の線だけである。
    pub(super) const fn from色と追加の太さ(色: 色, 追加の太さ: f64) -> Self {
        Self { 色, 追加の太さ }
    }

    /// 線の色。
    pub const fn 色(&self) -> 色 {
        self.色
    }

    /// 区間の太さに足す太さ。
    pub const fn 追加の太さ(&self) -> f64 {
        self.追加の太さ
    }
}
