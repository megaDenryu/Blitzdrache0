//! 四辺が同じ内余白: 枠の内側に、上下左右とも同じ長さで空ける余白。
//! スタイルへ渡す余白と、行の幅から引く左右の合計を、同じ1つの画素数から作る。2つを別々の数で持つと、片方だけ直したときに行が枠からはみ出す。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{上下左右の余白, 余白画素, 画素, 論理画素};

/// 四辺が同じ内余白とは、枠の内側に上下左右とも同じ画素数で空ける余白のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 四辺が同じ内余白(i8);

impl M不変Data for 四辺が同じ内余白 {}
impl MValueObject for 四辺が同じ内余白 {}

impl 四辺が同じ内余白 {
    /// 上下左右に空ける画素数から作る。
    pub(super) const fn from画素数(画素数: i8) -> Self {
        Self(画素数)
    }

    /// スタイルの内余白へ渡す値。
    pub(super) const fn 内余白(self) -> 上下左右の余白 {
        余白画素(self.0)
    }

    /// 左右の余白の合計。枠の幅から中身の幅を求めるときに引く。
    pub(super) fn 左右の合計(self) -> 論理画素 {
        画素(f32::from(self.0) * 2.0)
    }
}
