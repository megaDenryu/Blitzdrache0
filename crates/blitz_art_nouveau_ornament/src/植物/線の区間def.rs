//! 線の区間。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::点;

/// 線の区間とは、茎の線を折れ線にしたときの、隣り合う2点の間の1本の線分と、その線分を引く太さのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 線の区間 {
    始め: 点,
    終わり: 点,
    太さ: f64, // 筆の追加の太さを足す前の、線の全体の幅
}

impl M不変Data for 線の区間 {}
impl MValueObject for 線の区間 {}

impl 線の区間 {
    // 線分の始めの点・終わりの点と太さから作る。作るのは茎の姿だけである。
    pub(super) const fn from始めと終わりと太さ(始め: 点, 終わり: 点, 太さ: f64) -> Self {
        Self { 始め, 終わり, 太さ }
    }

    /// 線分の始めの点。
    pub const fn 始め(&self) -> 点 {
        self.始め
    }

    /// 線分の終わりの点。
    pub const fn 終わり(&self) -> 点 {
        self.終わり
    }

    /// 筆の追加の太さを足す前の、線の全体の幅。
    pub const fn 太さ(&self) -> f64 {
        self.太さ
    }
}
