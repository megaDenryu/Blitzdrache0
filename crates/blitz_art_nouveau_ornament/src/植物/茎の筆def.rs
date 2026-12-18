//! @explain 茎の筆。

use blitz_design::{MValueObject, M不変Data};

use crate::色::色;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 茎の筆 {
    色: 色,
    追加の太さ: f64,
}

impl M不変Data for 茎の筆 {}
impl MValueObject for 茎の筆 {}

impl 茎の筆 {
    // @explain 色と追加の太さから作る。作るのは茎の線だけである。
    pub(super) const fn from色と追加の太さ(色: 色, 追加の太さ: f64) -> Self {
        Self { 色, 追加の太さ }
    }

    pub const fn 色(&self) -> 色 {
        self.色
    }

    pub const fn 追加の太さ(&self) -> f64 {
        self.追加の太さ
    }
}
