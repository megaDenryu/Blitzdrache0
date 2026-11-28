//! 線の区間。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::点;

/// 線の区間とは、茎の線を折れ線にしたときの、隣り合う2点の間の1本の線分と、その線分を引く太さのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 線の区間 {
    始点: 点,
    終点: 点,
    太さ: f64, // 筆の追加の太さを足す前の、線の全体の幅
}

impl M不変Data for 線の区間 {}
impl MValueObject for 線の区間 {}

impl 線の区間 {
    // 線分の始点・終点と太さから作る。作るのは茎の姿だけである。
    pub(super) const fn from始点と終点と太さ(始点: 点, 終点: 点, 太さ: f64) -> Self {
        Self { 始点, 終点, 太さ }
    }

    /// 線分の始点。
    pub const fn 始点(&self) -> 点 {
        self.始点
    }

    /// 線分の終点。
    pub const fn 終点(&self) -> 点 {
        self.終点
    }

    /// 筆の追加の太さを足す前の、線の全体の幅。
    pub const fn 太さ(&self) -> f64 {
        self.太さ
    }
}
